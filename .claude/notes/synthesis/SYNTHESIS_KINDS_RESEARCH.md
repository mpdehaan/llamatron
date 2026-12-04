# Five Kinds of Synthesis: Waveguides, Scanned Shapes, Formants, Grains and Tape-Replay Keys

Research for llamatron's built-in synths, written as a textbook for the
maintainer who will build these in the backend's real-time code
(`src/backend/src/`). It builds on the notes already in
`.claude/notes/synthesis/`: `ENGINES_RESEARCH.md` (sections 6, 7, 8 and 9
already give string machines, formant choirs, linear-predictive speech and
first summaries of plucked, modal, bowed and blown models),
`EFFECTS_RESEARCH.md` (delay-line infrastructure, chorus and ensemble,
reverbs), `DELAYS.md` (fractional reads and moving delay times), `TAPE.md`
(hysteresis, head losses, wow and flutter, hiss, dropouts, a second
generation) and `WAVETABLES.md` (band-limited mip levels built off the
callback). Where those notes already settle a point, this one points to them
and goes further rather than repeating them.

Every source named here is a paper, a book or an open project with its
license. No commercial product, brand or maker is named. Every proposal is
described by what it does, never given a name a person would see: the names
are the user's.

The conventions of the cost figures: operations (a multiply, an add, a compare
or a table read each count one) per output sample per voice at 48 kHz, in
double precision; one percent of a 3 GHz core is about 625 cycles a sample at
that rate, and an operation is roughly one to two cycles once the compiler has
scheduled it. Effects are costed per instrument, since llamatron's effects
take the sum of an instrument's voices.

What llamatron already has that these chapters lean on: the voice wiring (an
oscillator block, a filter, an amp with Env 1 fixed to it, Env 2 fixed to the
cutoff through the filter's Env amount), three envelopes, four modulators, six
Mod Matrix slots whose sources include Osc 1 at audio rate and Per Note S&H,
two effects in order on the FX tab, a seeded random source per instrument and
note (`dsp::signed_draw`), `dsp::flushed` for denormals, biquads, a one-pole,
band-limited steps (`dsp/blep.rs`), an oversampler (`dsp/oversample.rs`),
`rustfft` already among the backend's crates, and the planned tape effect's
design of a delay line read from a drifting point with each note started early
by the delay's length, so that an effect which must look a little ahead costs
no lateness. The planned engines Pluck, Strings and Pipe (plucked, bowed and
blown models), Choir and Stringy (a string machine) are agreed and not built;
chapters 1, 3 and 5 say how this research serves them.

---

## 1. Waveguide Synthesis

### 1.1 What a musician hears and reaches for

A waveguide instrument behaves like the thing it models rather than like a
recording of it. A plucked string rings and dies with its high partials fading
first; plucked harder it is brighter, plucked near the bridge it is thin and
nasal, near the middle round and hollow. A bowed string needs a bow: too
little pressure and it whistles on its harmonics, too much and it crunches,
and in between it speaks with the sawtooth bite of a cello. A blown tube needs
breath: below a threshold it is only air, at the threshold it sputters into
tone, and overblown it jumps an octave or a twelfth. A musician reaches for
these for expression that an envelope cannot draw: the note's tone follows how
it is played, every repetition differs a little, and a held note lives. They
suit plucked basses and harps, koto and kalimba-like figures, sitar drones,
slow bowed pads, breathy flutes and reedy leads, and the uncanny sounds
between them, such as a string blown or a tube plucked.

### 1.2 The principle: traveling waves in delay lines

D'Alembert's solution of the ideal wave equation, `∂²y/∂t² = c² ∂²y/∂x²`, is
any shape traveling right plus any shape traveling left: `y(x, t) = y⁺(x −
ct) + y⁻(x + ct)`. Sampled in time at `T` and in space at `X = cT`, each
traveling wave is a delay line, one sample a spatial step, and the physical
displacement at a point is the sum of the two lines there (J. O. Smith,
"Physical Modeling Using Digital Waveguides", *Computer Music Journal* 16(4),
1992; and his online book *Physical Audio Signal Processing*, CCRMA, which is
the textbook for everything in this chapter). An ideal string of length `L`
fixed at both ends is two lines of `N/2` samples each, joined at each end by
an inverting reflection. Since the system is linear and time-invariant between
its ends, every loss and dispersion spread along the string can be gathered
into one filter at one point ("lumping"), and the two lines can be joined into
one loop of `N` samples, where `N = fs / f0`. That single loop is the
Karplus-Strong algorithm seen as physics.

Waves in a tube are the same mathematics with pressure and volume velocity in
place of displacement and force. A junction of two tubes of different
cross-section `A₁` and `A₂` reflects part of the wave and passes the rest,
with the reflection coefficient `k = (A₁ − A₂) / (A₁ + A₂)`; a chain of such
junctions is the Kelly-Lochbaum model of the vocal tract (J. L. Kelly and C.
Lochbaum, "Speech Synthesis", Proc. Fourth International Congress on
Acoustics, 1962), which chapter 3 uses.

### 1.3 The plucked string in detail

`ENGINES_RESEARCH.md`, 9.1, gives the Karplus-Strong loop and the Jaffe-Smith
extensions (tuning, decay stretching, pick position, dynamic level,
stiffness). Here is what a builder needs on top of that.

**Tuning the loop.** The pitch is set by the whole loop's phase delay at the
fundamental, not by the line's length alone: `N_line + τ_loss(f0) + τ_frac(f0)
+ τ_disp(f0) = fs / f0`. The two-point average `(1 + z⁻¹)/2` contributes half
a sample; a one-pole loss filter contributes a frequency-dependent amount that
must be computed at `f0`; each dispersion all-pass contributes its own phase
delay at `f0`. Leaving any of these out flattens the note by an amount that
grows with pitch: at 2 kHz a half-sample error is 36 cents.

**The fractional part.** A first-order Thiran all-pass, `A(z) = (a + z⁻¹)/(1 +
a z⁻¹)` with `a = (1 − d)/(1 + d)`, gives a flat magnitude and an exact delay
`d` at low frequencies; keep `d` between 0.5 and 1.5 by borrowing a sample
from the line, so the pole stays away from −1. Its weakness is a transient
when `a` changes (`DELAYS.md`, "Reading Between Samples"), which matters for
vibrato, glide and bends. Two remedies: smooth `a` per sample and accept a
faint warble, or use a third-order Lagrange interpolator, whose magnitude
stays at or below one when its delay is held between one and two samples
(Laakso, Välimäki, Karjalainen and Laine, "Splitting the Unit Delay", *IEEE
Signal Processing Magazine*, 1996), so it cannot make the loop unstable; its
gentle high-frequency loss is a little extra damping, folded into the
brightness control. The recommendation for llamatron: Lagrange in every loop
whose length can move (a played instrument's always can, through the Mod
Matrix's `Osc / Pitch`), with a test that sweeps every fraction and holds the
loop's gain at or below one.

**The loss filter and decay times.** A musician sets how long a note rings
(the time to fall 60 dB, `T60`) and how quickly the highs die. Per pass
through the loop the signal loses `g = 10^(−3 / (f0 · T60))`. A one-pole loss
filter `H(z) = g (1 − p) / (1 − p z⁻¹)`, with `0 ≤ p < 1`, makes the highs
decay faster as `p` grows; Välimäki and colleagues fit such a filter from two
decay times, one low and one high (V. Välimäki, J. Huopaniemi, M. Karjalainen
and Z. Jánosy, "Physical Modeling of Plucked String Instruments with
Application to Real-Time Sound Synthesis", *JAES* 44(5), 1996; B. Bank and V.
Välimäki, "Robust Loss Filter Design for Digital Waveguide Synthesis of String
Tones", *IEEE Signal Processing Letters*, 2003). The filter's magnitude must
stay below one at every frequency: with `g < 1` and the form above, it does.
Low notes ring longer in life than the loop's natural behavior gives, since a
low note passes the filter fewer times a second; computing `g` from the wanted
`T60` at each note, as above, settles that without the older decay-stretching
trick.

**Excitation.** What starts the string decides much of the tone:

- *Noise burst*: the classic. The line is filled, or a burst of `N` samples
  fed in, from the seeded noise source, so that every pluck differs and two
  voices in unison never lock (`.claude/rules/SYNTHS.md`). It sounds slightly
  rough, as a pick does.
- *Shaped displacement*: a triangle peaking at the pick position is the ideal
  plucked string's initial shape; deterministic and smooth, rounder than
  noise. A blend of the two is the most useful control.
- *Pick position* by the comb `1 − z^(−βN)` on the excitation, `β` from 0.05
  (by the bridge, thin) to 0.5 (the middle, hollow, every even harmonic gone).
- *Dynamics* by a low-pass on the excitation whose cutoff rises with the
  pluck's strength; a shown setting (velocity to excitation brightness), not a
  hidden connection (`.claude/rules/UX.md`, "Nothing hidden").
- *Feeding a running string.* A new pluck on a string still ringing adds its
  excitation into the line rather than clearing it, as a real string does: no
  click, and repeated notes have the slight build-up of a real instrument.
  Clearing the line is a click.

**Commuted synthesis.** A real instrument's body (the guitar's top and air
cavity, the harp's soundboard) is a long, rich filter after the string. Since
string and body are linear, their order can be swapped: the body's impulse
response is convolved into the excitation once, and the string is then excited
by that "plucked body" signal (J. O. Smith, "Efficient Synthesis of Stringed
Musical Instruments", ICMC 1993; M. Karjalainen, V. Välimäki and Z. Jánosy,
"Towards High-Quality Sound Synthesis of the Guitar and String Instruments",
ICMC 1993). llamatron has no samples, so the body is itself synthesized: a
bank of ten to forty two-pole resonators at a body's modes (for a guitar-like
body an air mode near 100 Hz, the top plate's first modes near 200 and 400 Hz,
a spread of weaker modes above, each with its own decay), struck once when the
instrument is compiled, giving a table of 50 to 200 ms. The voice then reads
that table as its excitation: the body costs nothing per sample. Its limit is
that a commuted body is fixed per pluck; a body that should change during a
note (a wah, a sweeping resonance) must be a real filter after the string.

**Dispersion.** A stiff string's partials run sharp, `f_n = n f0 √(1 + B n²)`.
A cascade of two to eight first- or second-order all-passes in the loop delays
the highs less than the lows (S. A. Van Duyne and J. O. Smith, "A Simplified
Approach to Modeling Dispersion Caused by Stiffness in Strings and Plates",
ICMC 1994; J. S. Abel, V. Välimäki and J. O. Smith, "Robust, Efficient Design
of Allpass Filters for Dispersive String Sound Synthesis", *IEEE Signal
Processing Letters*, 2010). A little gives piano and steel-string realism; a
lot gives bell-like, metallic clang, a sound of its own.

**Nonlinearities.**

- *Tension modulation*: a hard pluck stretches the string, raising its pitch
  until the energy dies; modeled by shortening the line by an amount
  proportional to the loop's smoothed energy (T. Tolonen, V. Välimäki and M.
  Karjalainen, "Modeling of Tension Modulation Nonlinearity in Plucked
  Strings", *IEEE Transactions on Speech and Audio Processing*, 2000). The
  note starts a few cents sharp and settles: very natural on basses and
  koto-like sounds.
- *A buzzing bridge*: the sitar and tanpura's curved bridge, or a fret buzz,
  limits the string's displacement against an obstacle. The repository
  `pichenettes/eurorack` (MIT) does this in
  `plaits/dsp/physical_modelling/string.h` by modulating the delay with the
  string's amplitude; a hard limit (a barrier the sample is reflected off) is
  the other way, harsher and needing oversampling.
- *Distortion and feedback*: an electric guitar's sustain comes from a
  clipping amplifier whose output feeds back into the string through the air
  (C. R. Sullivan, "Extending the Karplus-Strong Algorithm to Synthesize
  Electric Guitar Timbres with Distortion and Feedback", *CMJ* 14(3), 1990): a
  gain stage and a soft clip after the string, and a small, delayed share of
  the clipped signal added back into the loop. Endless, howling sustain,
  bounded by the clip.

### 1.4 The bowed string

`ENGINES_RESEARCH.md`, 9.3, introduces the model. The loop is split at the bow
point `β` into a bridge side and a nut side. Each sample: the string's
velocity at the bow, `v_s`, is the sum of the two waves arriving there; the
difference `Δv = v_bow − v_s` passes through a friction curve giving a
reflection `r(Δv)`, and `r · Δv` is added to both outgoing waves. The
Synthesis ToolKit's bow table (STK, Perry R. Cook and Gary P. Scavone,
`thestk/stk`, a permissive MIT-style license, `BowTable.h`) is `r = min(1,
(|slope · (Δv + offset)| + 0.75)^(−4))`, the slope set by bow force: high
force sticks longer. The physics behind it is M. E. McIntyre, R. T. Schumacher
and J. Woodhouse, "On the Oscillations of Musical Instruments", *JASA* 74(5),
1983, and the stick-slip "Helmholtz motion" it produces is a traveling
corner, which is why a bowed string is a sawtooth.

The playable range is Schelleng's: for a bow speed `v` and position `β`, the
force must lie between a minimum roughly proportional to `v / β²` and a
maximum roughly proportional to `v / β`. Below, the string slips on its higher
modes ("surface sound", a whistling); above, it crunches into raucous noise. A
good instrument maps its controls so that the middle of each range lies in the
playable band and the edges, which are expressive, are reachable. The bridge
reflection carries the loss filter; the output is the force at the bridge
through a body (commuted is not possible here, since the bow is nonlinear: the
body is a real resonator bank or a few biquads after the string, the violin's
air mode near 280 Hz, its main wood modes near 450 and 550 Hz, and the "bridge
hill", a broad lift at 2 to 3 kHz). A little filtered noise added to the bow
velocity gives rosin grain.

### 1.5 Blown tubes

`ENGINES_RESEARCH.md`, 9.4, gives the flute's jet and the clarinet's reed. The
additional points a builder needs:

- *Flute*: the jet delay is about a third to a half of the bore's; shortening
  it relative to the bore makes the tube overblow to its next register. The
  jet's nonlinearity is the cubic `x − x³` (STK `JetTable.h`), bounded on its
  input so that it cannot run away. The breath is an envelope of pressure plus
  noise scaled by that pressure, so a soft note is airy and a loud note pure.
  Vibrato is breath-pressure vibrato, a few percent of pressure at 4 to 6 Hz,
  which moves loudness and brightness more than pitch.
- *Clarinet*: the reed table `r = clamp(offset + slope · Δp, −1, 1)` (STK
  `ReedTable.h`, offset about 0.7 and slope about −0.3) at a cylindrical bore
  closed at the reed and open at the bell gives the odd harmonics; a conical
  bore (a saxophone or oboe) needs a different reflection at the narrow end
  and gives all harmonics, harder to keep stable (G. P. Scavone, *An Acoustic
  Analysis of Single-Reed Woodwind Instruments with an Emphasis on Design and
  Performance Issues and Digital Waveguide Modeling Techniques*, Stanford PhD
  thesis, 1997).
- *Brass*: the lips as a two-pole resonator tuned near the note, their output
  squared and clipped as the valve that lets air into the bore (STK
  `Brass.h`); sensitive, and best limited in range.
- P. R. Cook, "A Meta-Wind-Instrument Physical Model, and a Meta-Controller
  for Real-Time Performance Control", ICMC 1992, treats these as one family
  with shared parts, which is how llamatron should build them.

### 1.6 Relatives: banded waveguides and meshes

Banded waveguides (G. Essl and P. R. Cook, "Banded Waveguides: Towards
Physical Modeling of Bowed Bar Percussion Instruments", ICMC 1999) give each
mode of a bar or a glass its own short delay loop through a band-pass, so that
a bow or a mallet can excite inharmonic objects: bowed vibraphone, rubbed
glass, singing bowl. STK has `BandedWG`. A two-dimensional waveguide mesh (S.
A. Van Duyne and J. O. Smith, "Physical Modeling with the 2-D Digital
Waveguide Mesh", ICMC 1993) models a drum head or a plate but costs hundreds
to thousands of operations a sample and disperses unevenly; the modal bank of
`ENGINES_RESEARCH.md`, 9.2, is better value in llamatron.

### 1.7 Open implementations to learn from

| Project | License | What to read |
| --- | --- | --- |
| Synthesis ToolKit, `thestk/stk` (Cook and Scavone) | MIT-style | `Plucked`, `Mandolin` (commuted), `Bowed`, `BowTable`, `Flute`, `JetTable`, `Clarinet`, `ReedTable`, `Saxofony`, `Brass`, `BandedWG`, `StifKarp` |
| `pichenettes/eurorack` | MIT | `plaits/dsp/physical_modelling/string.h` (dispersion, damping, bridge buzz); `elements/dsp/` (exciter with bow, blow and strike, string and tube resonators); `rings/dsp/string.cc` |
| Surge XT, `surge-synthesizer/surge` | GPL-3.0-or-later | its string oscillator: two Karplus-Strong lines with several exciter modes, oversampled, a clean modern example in a synth's oscillator slot |
| Faust, `grame-cncm/faustlibraries`, `physmodels.lib` | per function, mostly LGPL with the Faust exception or MIT-style; check each | waveguide building blocks, a bowed string, flutes, clarinets, a commuted guitar |
| Csound | LGPL-2.1 | `wgpluck2`, `wgbow`, `wgflute`, `wgclar`, `wgbrass`, `repluck`, `streson` (a string resonator for any input) |
| SuperCollider | GPL-3.0 | `Pluck`, `CombL`, and the sc3-plugins' physical models |

### 1.8 Cost

| Model | Operations a sample a voice |
| --- | --- |
| Plain Karplus-Strong loop | 6 to 10 |
| Plucked string with Lagrange tuning, one-pole loss, pick comb, commuted body read | 30 to 40 |
| Plus four dispersion all-passes and tension modulation | 50 to 70 |
| Bowed string with bow table, bridge loss, a five-biquad body | 60 to 90 |
| Flute or clarinet with breath noise | 30 to 50 |
| Any of the above oversampled twice for the top octave | ×2.2, including the half-band filters |

Even the costliest is well under a percent of a core for a voice: waveguides
are the cheapest way to sound real.

### 1.9 Pitfalls

- *Stability.* The loop's gain must stay at or below one at every frequency
  and every setting: the loss filter below one, all-passes and dispersion
  exactly one, the interpolator passive, and every nonlinearity in the loop
  bounded (a rational tanh after the bow, reed or jet tables). A not-a-number
  check on the loop's output, resetting the line, is the guard every
  saturating loop must have (`.claude/rules/SYNTHS.md`).
- *Denormals.* A loop decaying for seconds passes through denormal numbers,
  which on some processors cost a hundred times as much. Use `dsp::flushed` on
  the loop's state, or set the processor's flush-to-zero mode on the audio
  thread, and end the voice when its loop's energy falls below −120 dB.
- *Aliasing.* The loop's own low-pass keeps a linear string clean. Nonlinear
  junctions (bow, reed, jet, buzz, clip) make harmonics; at high notes, where
  the loop is short and passes much of the band, oversample the voice twice,
  which is cheap here. The noise excitation is broadband and aliases nothing.
- *High notes.* At 4 kHz the loop is 12 samples, and the loss and dispersion
  filters' delays are a large share of it: tuning errors grow, and dispersion
  must be reduced. Oversampling the loop doubles its length and is the clean
  answer; failing that, the engine limits its range.
- *Low notes.* The line's length is the sample rate over the lowest frequency,
  2,400 samples for 20 Hz at 48 kHz; allocate it, and every other line, when
  the instrument is compiled.
- *Clicks.* Note-off on a plucked string is a damper: raise the loss over 20
  to 50 ms, never cut the line. Retriggering adds to the line. Pitch changes
  move the read point smoothly through Lagrange; a glide on a waveguide sounds
  like a string being tightened, which is right.
- *Nothing hidden.* Pressure for a bow or breath needs an envelope. In
  llamatron Env 1 is fixed to the Amp; the waveguide engines need a pressure
  source too. Either Env 1 drives the exciter as well (a new fixed connection,
  needing the user's yes) or the exciter's pressure is a Mod Matrix
  destination with a default route. This is a decision for the user.

### 1.10 Mapping to an instrument's tabs

The Oscillators tab holds the model: the exciter's kind (pluck, bow, blow,
strike) and its own settings, then the resonator's. Suggested gauges: Position
(pick or bow point, 0 to 50%), Hardness (excitation brightness), Noise (blend
of noise and shaped displacement), Decay (T60 at low frequencies, 0.1 to 30
s), Damping (how much faster the highs decay), Stiffness (dispersion), Buzz
(bridge nonlinearity), Tension (pitch rise on hard notes), Body (choice of
synthesized bodies, with size), and for the bow and breath, Pressure and
Speed. Mod Matrix destinations: `Osc / Position`, `Osc / Pressure`, `Osc /
Damping`, `Osc / Stiffness`, `Osc / Buzz`, besides the existing `Osc / Pitch`,
`Osc / Detune` and `Osc / Fine`. The filter and amp follow as on every engine,
the filter often left wide open since the model shapes its own tone. Per Note
S&H to Position makes each pluck land in a slightly different place, the most
natural variation a plucked instrument has.

### 1.11 Suggested oscillator blocks

- **A waveguide core shared by the planned plucked, bowed and blown engines**,
  in `dsp/` as llamatron's rules ask for code several kinds use: one loop with
  Lagrange tuning, a loss filter set by two decay times, optional dispersion,
  and a slot for an exciter; each planned engine is that core with its
  exciter. It sounds like nothing alone and makes the three engines consistent
  and cheap to build.
- **A plucked string with a synthesized body** (an addition to the planned
  plucked-string engine): noise and shaped plucks blended, pick position,
  velocity to brightness as a shown setting, a body chosen from a few
  synthesized resonator banks commuted into the pluck at compile time, tension
  pitch rise and a buzzing-bridge control. It sounds like guitar, harp, koto
  or sitar depending on its body and buzz, and like a metallic clang when the
  stiffness is high.
- **A bowed string with a playable pressure and speed** (the planned bowed
  engine): the friction junction, Schelleng's range mapped to the middle of
  the gauges, rosin noise, a violin-family body as a resonator bank after the
  string. Slow swells of cello and viola, whistling harmonics at light
  pressure, scratch at heavy pressure.
- **A blown tube with breath, register and reed choice** (the planned blown
  engine): jet or reed exciter, overblowing by a register gauge, breath noise
  following pressure. Airy flutes, hollow clarinets, the sputter of a note
  just speaking.
- **A bowed or struck bar**, banded waveguides with four to eight modes:
  rubbed glass, bowed vibraphone, singing bowls; costlier than the modal drums
  but able to sustain.
- **A Karplus-Strong oscillator type for the Basic engine**: the plain loop
  with pick position and decay, followed by llamatron's existing filter and
  envelopes. The cheapest way to put a plucked tone into any patch, and
  familiar from decades of synthesizers.

### 1.12 Suggested effects

- **A tuned string resonator for any sound**: a bank of two to six waveguide
  loops tuned to the playing note's pitch (read from the newest note) or to a
  fixed chord, excited by the instrument's own output, with Decay, Damping and
  Mix. A drum loop or noise through it rings out as sympathetic strings, a
  tanpura's halo or a metallic chord. Csound's `streson` and the resonator of
  `pichenettes/eurorack`'s `rings` are the open references. Cost: 15 to 30
  operations a string.
- **A feedback-sustain stage**: a clip and a delayed share fed back into a
  resonator tuned to the note, for endless electric-guitar-like sustain on any
  oscillator; bounded by its clip, with a gain ceiling.
- **A resonant tube effect**: a short bore loop with a reed or jet
  nonlinearity fed by the instrument, which makes any sound breathe through a
  pipe; experimental and characterful.

---

## 2. Scanned Synthesis

### 2.1 What a musician hears and reaches for

Scanned synthesis plays a shape. A string of masses joined by springs is given
a shape (struck, plucked or pushed) and left to move as such a string would,
slowly, at the rates of a hand's gesture, from a fraction of a hertz to about
fifteen. Meanwhile the shape is read out, scanned, as a waveform at the note's
pitch. The pitch is the scan's; the timbre is the shape's, and so the timbre
moves by itself: a struck note starts bright and jagged and settles as the
shape smooths and sinks toward its rest, as if a wavetable were being swept by
physics rather than by an envelope. Pushing on the string while it sounds
bends its timbre the way a finger pressing a drum head bends its tone. A
musician reaches for it for evolving pads, timbres that ring and settle, and
sounds that respond to a gesture in a way that feels physical without sounding
like any physical instrument: halfway between a wavetable and a plucked
string.

### 2.2 Principle and history

Scanned synthesis was introduced by Bill Verplank, Max Mathews and Robert Shaw
("Scanned Synthesis", Proceedings of the International Computer Music
Conference, 2000), from the observation that a performer's control of timbre
is best at the haptic rates of the hand while hearing needs the audio rate of
pitch: decouple the two. The dynamic system runs slowly; the scan runs fast.
Richard Boulanger's writing on Csound's opcodes (in *The Csound Book*'s
companion material and the Csound manual, whose text describes the opcodes)
explains the practical use, and Paris Smaragdis implemented the Csound opcodes
`scanu` (the update of the masses) and `scans` (the scan), under Csound's
LGPL-2.1.

### 2.3 The mathematics

Take `M` masses (64 to 256), positions `x_i`, velocities `v_i`, masses `m_i`.
The forces on mass `i`:

- springs to the masses it is connected to, `Σ_j k_ij (x_j − x_i)`; for a
  closed string (a ring) `j = i ± 1` with wrap-around, for an open string the
  ends are fixed; Csound allows any connection matrix, so the network can be a
  mesh or something no physical object is;
- a centering spring pulling it back to rest, `−c_i x_i`;
- damping, `−d_i v_i`;
- an outside force `F_i(t)`: a hammer at note-on, a continuous push from a
  modulator, or an audio signal fed in.

Integrate with the semi-implicit (symplectic) Euler step at an update rate
`f_u` with step `h = 1 / f_u`:

    v_i ← v_i + h · (Σ_j k_ij (x_j − x_i) − c_i x_i − d_i v_i + F_i) / m_i
    x_i ← x_i + h · v_i

Symplectic Euler keeps an undamped system's energy bounded rather than letting
it grow, which explicit Euler does not. It is stable while `ω_max h < 2`,
where `ω_max` is the network's highest natural frequency; for a ring of equal
springs `ω_max = √((4k + c)/m)`. The engine computes `ω_max` from the settings
when the instrument is compiled and limits the stiffness so the bound holds
with a margin, never at the edge.

The update rate is a design choice. The original authors ran the masses at
haptic rates and heard a smooth timbre only by interpolating; a rate of 500 Hz
to 2 kHz gives livelier motion. Csound updates the masses at a rate set by the
opcode's period. For llamatron, an update every 32 or 64 samples (750 or 1,500
updates a second at 48 kHz) is right, and the motion's own frequencies stay
below about 20 Hz by the choice of stiffness and mass, so that the motion is
heard as timbre and not as a second pitch.

**The scan.** A phase `φ` runs at the note's frequency. The scan path is an
ordering of the masses: in their physical order the wave is the string's
shape; in another order (a stride of 3, a seeded permutation) the same motion
gives a far richer, noisier spectrum, which Csound's `scans` allows by a
trajectory table. The output is the shape read at `φ · M` along the path, with
interpolation between masses (cubic, since linear gives corners) and between
the previous and current update (a linear crossfade over the update period),
so the waveform never steps at the update rate. Without the second
interpolation the update rate is heard as a buzz.

### 2.4 Aliasing: the central difficulty

A shape of `M` points scanned at `f0` holds harmonics up to `(M/2) · f0`. At
200 Hz with 128 masses that is 12.8 kHz, clean; at 1 kHz it is 64 kHz, and the
upper harmonics fold back. Cubic interpolation smooths but does not
band-limit. Three remedies, in rising quality:

1. *Spatial smoothing tied to pitch*: low-pass the shape across masses before
   scanning, more for higher notes. Cheap and approximate.
2. *Band-limited tables from each update*, as `WAVETABLES.md` builds per-block
   spectra: at each update, an FFT of the `M`-point shape (128 points, about
   2,000 operations with `rustfft`) gives its harmonics; the voice keeps only
   those under Nyquist for its pitch and builds the table it scans by an
   inverse FFT, or keeps two tables and crossfades. Every 32 samples that is
   about 100 operations a sample: affordable, and exact.
3. *Additive scanning*: with the harmonics in hand, the voice sums the first
   `H` of them directly with a sine table, `H` limited by Nyquist; costly
   above 32 harmonics.

The recommendation is the second, with the FFT size equal to the mass count,
so that a shape's spectrum is exact and no harmonic above the note's Nyquist
is ever played.

### 2.5 Sharing the shape

One network per voice gives every note its own strike, which is natural for
plucked uses. One network per instrument, scanned by every voice at its own
pitch, gives a single "instrument body" that all notes share: striking it on
any note brightens every held note at once, and a chord's timbre moves
together. Both are musical; the shared network is a sixth of the cost of a
six-note chord, and is the original authors' idea of a hand on the instrument.
The shared network's strike is then triggered by notes, by a modulator, or by
both, which the user decides.

### 2.6 Open implementations to learn from

| Project | License | What to read |
| --- | --- | --- |
| Csound, `scanu`, `scanu2`, `scans`, `scanmap`, `scantable` | LGPL-2.1 | the update with a connection matrix, masses, centering and damping tables, the hammer's initial shape, audio input as force, and the trajectory table |
| The original paper, Verplank, Mathews and Shaw 2000 | (paper) | the separation of haptic and audio rates and the examples of strings and rings |
| SuperCollider and Pure Data community examples | GPL-3.0 and BSD-3 respectively, where a given example says so | small mass-spring patches; useful as experiments, not as references |

The Csound manual's examples are the most complete; the opcodes' source is in
Csound's `Opcodes/scansyn.c`.

### 2.7 Cost

| Stage | Operations a sample a voice |
| --- | --- |
| Mass update, 128 masses, every 32 samples (about 12 operations a mass) | about 50 |
| Band-limited table from an FFT each update (forward and inverse, 128 points) | about 100 |
| Scan with cubic interpolation and crossfade between updates | 15 to 25 |
| Total, a network per voice | 150 to 180 |
| Total, a shared network and a table per voice | about 30 a voice plus 150 for the instrument |

Moderate: a pad of eight voices with their own networks costs about as much as
one oversampled ladder filter on each.

### 2.8 Pitfalls

- *Stability* as in 2.3: the bound on stiffness computed from settings, a soft
  clamp on positions (a rational tanh scaled to the shape's range), and a
  not-a-number check that resets the network to rest.
- *DC and drift*: the centering spring holds the shape near zero, but a shape
  pushed to one side scans as a DC offset; a DC blocker after the scan, and a
  mean subtracted from the shape before the table is built.
- *Loudness*: a settling shape loses amplitude as it smooths. The engine
  normalizes the scanned wave's level slowly, or offers that as a setting,
  since a musician sometimes wants the decay.
- *Clicks*: the hammer adds a smooth shape (a raised cosine across a few
  masses), never a jump of one mass; re-striking adds to the motion.
- *Denormals* in the slowly decaying velocities: `dsp::flushed`.
- *Determinism*: a seeded permutation for the scan path and seeded hammer
  variations, so renders repeat.

### 2.9 Mapping to an instrument's tabs

Oscillators tab: Masses (a count: 32, 64, 128 or 256, chosen), Stiffness,
Centering, Damping, Strike Shape (a choice of hammer shapes: a raised cosine,
a step, a noise burst), Strike Position and Width, Strike Force (velocity
scaling it as a shown setting), Path (in order, every second, every third, a
seeded jumble), Shared (per note or one for the instrument), and Push, an
outside force at a point. Mod Matrix destinations: `Osc / Stiffness`, `Osc /
Damping`, `Osc / Push`, `Osc / Strike Position`; an LFO to Push makes the
timbre breathe, a Snail to Push makes it wander chaotically. A second use is
as a source: the position of one mass is a slow, physical modulator, a Mod
Matrix source that rings and settles when struck.

### 2.10 Suggested oscillator blocks

- **An oscillator type whose wave is the shape of a slowly moving string of
  masses**, struck at each note, scanned at the note's pitch and band-limited
  from each update's spectrum, with stiffness, centering, damping, strike and
  path controls, per note or shared across the instrument. It sounds like a
  wavetable sweeping itself: bright and jagged at the strike, settling to a
  round tone; with a jumbled path, a glassy, noisy shimmer that calms.
- **The same oscillator driven by audio**: the instrument's own Osc 1 (or
  noise) fed into the masses as force, so the shape is shaken at audio rate
  and filtered by the network's dynamics: a gritty, living timbre between
  feedback and resonance.
- **A modulator from the mass network**: one or several masses' positions as
  Mod Matrix sources, struck by notes or a clock; physical, ringing modulation
  at haptic rates, a new kind beside the LFOs and the chaotic modulators of
  `MODULATORS_RESEARCH.md`.

### 2.11 Suggested effects

- **A timbre-shaking effect**: the instrument's output written as force into a
  network whose shape is then scanned at the pitch of the newest note and
  mixed with the dry sound; a resynthesis color, part vocoder, part
  resonator. Experimental; its value is unproven and it is offered as a
  proposal to try, not a priority.
- Scanned synthesis is above all an oscillator technique; it gives the effects
  chain little beyond that.
---

## 3. Formant Synthesis

### 3.1 What a musician hears and reaches for

A voice is recognized by its formants: the resonances of the throat and mouth
that stay put while the pitch moves. Sing "ah" on any note and the peaks near
700 and 1,100 Hz stay; change to "ee" and they jump to 300 and 2,300 Hz. A
synthesizer that places such peaks independently of pitch sounds vocal, from a
choir's "ah" pad to a talking lead that slides from "oo" to "ah" with a
filter-like sweep, to the buzzy, robotic voices of early electronic music. A
musician reaches for formants for choirs and vocal pads, for leads that seem
to speak, for basses that "yoy" and "wow", and for giving any raw oscillator
the warmth of a body. The formants are also the right tool for instrument
bodies other than the voice: a violin's or a horn's fixed resonances are
formants too.

### 3.2 The source-filter model

Fant's acoustic theory of speech production (G. Fant, *Acoustic Theory of
Speech Production*, 1960) treats a voiced sound as a source, the glottis's
pulses of air, filtered by the vocal tract, whose resonances are the formants,
and radiated from the lips, which lifts the spectrum about 6 dB an octave.
`ENGINES_RESEARCH.md`, section 7, gives formant tables for spoken vowels, the
parallel and cascade forms, FOF in brief and the choir; section 8 gives
linear-predictive speech. This chapter adds what a builder needs for each
part.

**The glottal source.** A saw is a crude glottal source; a real one has a
shape that matters for tone. The Liljencrants-Fant model (G. Fant, J.
Liljencrants and Q. Lin, "A Four-Parameter Model of Glottal Flow", *STL-QPSR*,
1985) describes the flow's derivative in one period as a growing sinusoid
during the opening, a sharp negative peak at closure (the main excitation,
giving the voice's brightness) and an exponential return. Fant's later
one-parameter form (G. Fant, "The LF-Model Revisited", *STL-QPSR*, 1995)
drives all four from a single shape value `Rd`, from about 0.3 (pressed,
bright, brassy) to 2.7 (breathy, soft, dark). That single parameter is a
superb musical control. Rosenberg's polynomial pulse (A. E. Rosenberg, "Effect
of Glottal Pulse Shape on the Quality of Natural Vowels", *JASA*, 1971) is a
cheaper approximation.

The LF pulse has a corner at closure and so must be band-limited. The clean
way in llamatron is the `WAVETABLES.md` way: tables of the LF pulse's
derivative for a dozen `Rd` values, each with its band-limited mip levels,
built when the instrument is compiled, the oscillator crossfading between
neighboring `Rd` tables. Aspiration noise (filtered noise, gated by the
glottal cycle so that it pulses with the voice, as real breath does) and
jitter (a fraction of a percent of random period variation, seeded) and
shimmer (a similar random amplitude variation) bring it alive; without them
even a perfect vowel sounds like a machine.

**The tract as formant filters.** Three forms, each with its uses:

- *Parallel bank* (`ENGINES_RESEARCH.md`, 7.2): robust under fast modulation,
  each band an SVF (`QUALITY_RESEARCH.md`, 3.2), levels set per formant. Its
  flaw is that the levels between vowels must be supplied, and band-passes in
  parallel cancel partly where they overlap, so alternate signs (as Klatt's
  parallel branch does) or a cascade is needed for natural vowels.
- *Cascade*: second-order resonators in series, each normalized to unit gain
  at DC, `H_k(z) = (1 − 2r cos θ + r²) / (1 − 2r cos θ z⁻¹ + r² z⁻²)`, with `r
  = e^(−π B / fs)` and `θ = 2π F / fs`. The relative levels of the formants
  then come out right by themselves, as they do in a real tract (D. H. Klatt,
  "Software for a Cascade/Parallel Formant Synthesizer", *JASA* 67(3), 1980).
  The direct-form coefficients above must not be modulated fast; under
  modulation the same resonance is built as an SVF with its gain set to match.
- *A tube model*: a Kelly-Lochbaum chain of 20 to 44 sections (section 1.2)
  whose cross-sections are the tract's shape, with a nasal branch for "m" and
  "n". The open project Pink Trombone (Neil Thapen, MIT license) is an
  excellent, small reference: a 44-section tract with a nasal tract, an
  LF-style glottis, and the tract run twice a sample for stability and a
  better top. Formants are not set directly but emerge from the shape, which
  is truer and harder to control; tables of tract shapes for vowels come from
  published measurements (B. H. Story, I. R. Titze and E. A. Hoffman, "Vocal
  Tract Area Functions from Magnetic Resonance Imaging", *JASA*, 1996). Glides
  between shapes are naturally smooth.

**Formant values for singing.** Sung vowels differ from spoken ones: trained
singers lower the larynx, which brings the "singer's formant", a cluster of F3
to F5 near 2.5 to 3.2 kHz that carries a voice over an orchestra (J. Sundberg,
*The Science of the Singing Voice*, 1987). Average values per voice type
(bass, tenor, alto, soprano) are widely published; the parameters below are
typical of those tables for the sung vowel "a":

| Voice | F1 | F2 | F3 | F4 | F5 |
| --- | --- | --- | --- | --- | --- |
| Bass | 600 | 1040 | 2250 | 2450 | 2750 |
| Tenor | 650 | 1080 | 2650 | 2900 | 3250 |
| Alto | 800 | 1150 | 2800 | 3500 | 4950 |
| Soprano | 800 | 1150 | 2900 | 3900 | 4950 |

with bandwidths rising from about 60–80 Hz at F1 to 120–200 Hz at F5, and F4
and F5 some 20 to 40 dB below F1. A soprano singing above F1 (above about 700
Hz) moves her F1 up to follow her pitch ("formant tuning"), since a formant
below the fundamental has nothing to resonate; a synthesizer does well to do
the same, raising F1 to just above the note when the note is higher, as a
shown setting.

### 3.3 FOF: formant wave functions

Rodet's FOF (X. Rodet, "Time-Domain Formant-Wave-Function Synthesis",
*Computer Music Journal* 8(3), 1984) replaces each formant filter by grains:
at each glottal period, each formant starts a grain

    s(t) = A · e^(−αt) · sin(ωt + φ) · E(t),   α = π · B,   ω = 2π · F

where `E(t)` is a raised-cosine attack, `(1 − cos(βt))/2` for `t < π/β`, and 1
after; the grain ends after a few tens of milliseconds by a second, slower
raised-cosine fade. Without the attack, a grain is exactly the impulse
response of a two-pole resonator, so FOF with a sharp attack equals a pulse
train through a filter bank. The attack's length `π/β` shapes the skirts of
the formant's spectrum: a longer attack narrows the skirts and softens the
sound. The decisive advantage of FOF is that a formant's center, bandwidth and
skirt can be changed per grain, at each period, cleanly, and that a
fundamental below about 30 Hz turns the voice into a train of separate "drops"
of resonance: the same algorithm goes from a choir to a rhythmic, bubbling
texture as the pitch falls, a classic of computer music.

Cost: grains overlap `f0 · duration` deep: at 220 Hz with 20 ms grains, four
or five per formant, twenty to twenty-five for five formants. A grain's
sinusoid is a recursive rotation (a complex multiply, four multiplies and two
adds) times a decaying gain (one multiply), about 8 to 10 operations a grain:
200 to 250 operations a sample a voice. Csound's `fof` and `fof2` (LGPL-2.1,
Michael Clarke's implementation) are the canonical open references; `fog`
applies the same windows to a stored waveform rather than a sine (granular,
chapter 4).

### 3.4 VOSIM and its relatives

VOSIM (W. Kaegi and S. Tempelaars, "VOSIM: A New Sound Synthesis System",
*JAES* 26(6), 1978) is a period made of `N` pulses, each a `sin²` of width
`T`, each pulse `b` times the last (a decay), followed by a silence `M`. The
fundamental is `1 / (N T + M)`; the formant sits near `1 / T`; the decay `b`
and count `N` set the formant's bandwidth. It is very cheap (a sine table and
a counter), and since `sin²` begins and ends with zero slope it aliases
little. It sounds buzzy, nasal and robotic: the speaking machines of the
1970s. Pulsar synthesis (C. Roads, *Microsound*, 2001) generalises it: each
period a "pulsaret" of any shape followed by silence, the pulsaret's width
setting the formant and its shape the formant's character. The repository
`pichenettes/eurorack` (MIT) has compact, band-limit-aware oscillators of this
family in `plaits/dsp/oscillator/` (a VOSIM oscillator, a "grainlet"
oscillator and a sine-segment "Z" oscillator, read for their structure) used
by its grain-formant model. Csound has a `vosim` opcode (LGPL-2.1).

A related trick is the synced formant oscillator: a sine at the formant
frequency, hard-synced to the fundamental and windowed by a period-long
envelope so that the reset makes no jump (the "window function" synthesis of
`QUALITY_RESEARCH.md`'s family). Two or three of them summed make a cheap,
clean vowel.

### 3.5 Vowel morphing

A vowel control should be a single gauge sliding through an ordered list of
vowels (for example u, o, a, e, i, the order of the vowel triangle's rim, so
that neighbors sound like neighbors). Each formant's frequency and bandwidth
is interpolated in the logarithm of frequency (so that a glide is even to the
ear), and its level in decibels. A second gauge, Formant Shift, multiplies
every formant frequency by a ratio of up to an octave either way: lower is a
bigger, darker throat, higher a smaller one, the independent "size" a singer
cannot change. A third chooses the voice type's table. All three are Mod
Matrix destinations; an LFO on the vowel is a "wah-wah" made of speech, an
envelope on it makes each note say "ya" or "wow".

### 3.6 Open implementations to learn from

| Project | License | What to read |
| --- | --- | --- |
| Csound, `fof`, `fof2`, `fog`, `vosim`, and its manual's tables of formant values | LGPL-2.1 | FOF grains with attack and decay windows, octaviation |
| Pink Trombone (Neil Thapen) | MIT | a Kelly-Lochbaum tract with nasal branch and LF glottis, in a few hundred lines |
| eSpeak NG, `espeak-ng/espeak-ng`, its `klatt.c` | GPL-3.0-or-later | a working Klatt cascade-parallel synthesizer |
| Praat (Boersma and Weenink) | GPL-3.0-or-later | glottal models, Klatt grid, formant analysis; for research, not real time |
| `pichenettes/eurorack`, `plaits/dsp/speech/` and `plaits/dsp/oscillator/` | MIT | a naive formant speech voice, VOSIM and grainlet oscillators |
| Vital, `mtytel/vital`, `src/synthesis/filters/formant_filter.cpp` | GPL-3.0 | a morphing vowel filter usable on any oscillator |
| STK, `VoicForm`, `FormSwep` | MIT-style | a formant voice with phonemes and a sweepable resonance |
| Faust, `vaeffects.lib` and `physmodels.lib` | per function | vocal formant filters (`formantFilterbank`) and a singing-voice model |

### 3.7 Cost

| Form | Operations a sample a voice |
| --- | --- |
| VOSIM or synced-sine formant oscillator | 8 to 20 |
| Glottal LF table oscillator with aspiration and jitter | 25 to 35 |
| Parallel bank of five SVFs | 50 to 60 |
| Cascade of five resonators, as SVFs | 50 to 60 |
| FOF, five formants at 220 Hz | 200 to 250 (more at higher pitch) |
| Kelly-Lochbaum tract, 44 sections, run twice a sample, with nasal branch | 350 to 450 |

A choir of six voices with an LF source and a five-formant bank is about 500
operations a sample: under one percent of a core.

### 3.8 Pitfalls

- *Formants above Nyquist*: a shifted F5 at 4.9 kHz is safe at 48 kHz, but a
  formant shift of an octave up puts it near 10 kHz, and a grain or resonator
  above about 0.45 of the sample rate rings as a wrong, folded tone; drop or
  fade any formant whose frequency passes `dsp`'s highest share.
- *High fundamentals*: above about 600 Hz the harmonics sample the formants
  sparsely, and a vowel becomes hard to hear; formant tuning (3.2) is the
  musical remedy, a limit to the vowel gauge's effect the honest one.
- *Level*: narrow resonances on a pulse source give tall peaks; each formant's
  gain is set from its bandwidth so that the vowel's loudness holds as it
  morphs, and a gentle clip guards the sum.
- *Modulation*: only SVF (TPT) resonators are modulated per sample
  (`QUALITY_RESEARCH.md`); direct-form biquads are not. FOF grains take their
  parameters at their start, so FOF never zips.
- *The source's band-limiting*: the LF pulse and any pulse train need the
  tables or band-limited steps of `dsp/blep.rs`.
- *Determinism*: jitter, shimmer and aspiration from the seeded source, per
  note.

### 3.9 Mapping to an instrument's tabs

Oscillators tab: a glottal source with Shape (`Rd`, pressed to breathy),
Breath (aspiration level), Jitter and Shimmer; or a FOF or VOSIM oscillator
with Formant, Width and Decay. Filters tab: a vowel filter type with Vowel,
Shift, Voice (bass to soprano) and Sharpness (bandwidth scale), its Env amount
moving the vowel rather than a cutoff, which keeps the fixed Env 2 connection
meaningful. Mod Matrix: `Filter / Vowel`, `Filter / Shift`, `Osc / Shape`,
`Osc / Breath`, `Osc / Formant`. A choir's spread (detune, vibrato rate,
formant variation per voice) belongs on the engine's own tab, its per-voice
randomness drawn from Per Note S&H's seeding, so that every render repeats.

### 3.10 Suggested oscillator blocks

- **A glottal-pulse oscillator type**: band-limited tables of the voice's own
  pulse across one shape gauge from pressed to breathy, with breath noise
  pulsing with the cycle, jitter and shimmer. Through the existing filters it
  sounds warmer and more human than a saw; through a vowel filter it is a
  voice.
- **A formant-grain oscillator type** (FOF, or the cheaper VOSIM and
  synced-sine forms as its economy choice): one to five formants placed
  independently of pitch, with width and decay; a vocal lead or pad at normal
  pitches, bubbling trains of resonant drops at very low ones.
- **A choir engine** (the planned Choir): four to eight voices a note, each a
  glottal source with its own detune, vibrato and slight formant offset,
  through a five-formant cascade with vowel, shift and voice type, and
  singer's-formant emphasis; "ah" and "oo" pads that sound sung rather than
  filtered.
- **A vocal-tract tube engine**, later: the Kelly-Lochbaum tract with a shape
  morphed between vowel shapes and a nasal branch; the most natural vowel
  glides of all, and strange, throaty sounds when the shape is pushed beyond
  any human tract.

### 3.11 Suggested effects

- **A vowel filter for any sound**: five SVF formants morphing along an
  ordered list of vowels, with shift, voice type, sharpness and mix,
  modulatable; a saw becomes a voice, a drum loop talks, a pad sings. The
  single most useful thing this chapter offers the effects chain.
- **A fixed-body resonance effect**: a few formants set to an instrument
  body's resonances (a violin's, a horn's, a wooden box's) and held, giving an
  oscillator a body; cheaper and more controllable than a full resonator bank.
- **An envelope-following talking filter**: the vowel gauge moved by the
  input's loudness (an envelope follower inside the effect, its amount shown),
  so that louder playing opens "oo" to "ah": an auto-wah made of vowels.

---

## 4. Granular Synthesis

### 4.1 What a musician hears and reaches for

Granular synthesis takes sound apart into grains, short windowed fragments of
1 to 200 ms, and plays many of them, overlapping, from chosen places at chosen
speeds. Heard one at a time a grain is a click or a blip; heard by the hundred
they fuse into a texture whose character is set by the grains' statistics:
where they come from, how long they last, how dense they are, how their pitch
and position scatter. Because a grain's playback speed and its source position
are independent, granular synthesis separates pitch from time: a sound can be
held still while its pitch moves, slowed without dropping its pitch, or
shifted in pitch without changing its length. A musician reaches for it for
frozen chords that hang in the air, clouds and smears that blur a part into a
wash, shimmering octave-up halos, echoes that scatter, reverse and rise in
pitch, glitchy stutters, and pads built from a single held moment.

### 4.2 Principles

Dennis Gabor proposed acoustic quanta in "Acoustical Quanta and the Theory of
Hearing" (*Nature* 159, 1947). Iannis Xenakis composed with clouds of grains
(*Formalized Music*, 1971). Curtis Roads gave the first computer
implementation and later the field's textbook (*Microsound*, MIT Press, 2001);
Barry Truax made it real-time ("Real-Time Granular Synthesis with a Digital
Signal Processor", *CMJ* 12(2), 1988). The building block is one grain:

    g(t) = w((t − t₀)/D) · s(p₀ + r · (t − t₀))

where `w` is a window over the grain's duration `D`, `s` the source read from
position `p₀` at rate `r` (1 for original pitch, 2 an octave up, −1 reversed),
with a gain and a pan. A stream of grains is scheduled by a density (grains a
second) and has, per grain, randomized offsets: position spray, pitch spray,
duration spray, pan spray, reverse probability, all from a seeded source.

**Windows.** The window decides how smooth a grain is. A Hann window `(1 − cos
2πx)/2` is the usual choice: smooth, with low side lobes, and two Hann windows
overlapping by half sum to a constant, so a stream of grains at "overlap 2"
has no amplitude ripple. A Tukey (cosine-tapered flat) window holds more of
the grain at full level and suits long grains; a Gaussian has the cleanest
spectrum; an "expodec" window (sharp attack, exponential decay) makes
percussive, plucked grains, its reverse a swelling one. Windows are read from
a table built when the effect is made. A rectangular window clicks on every
grain and is useful only as a deliberately glitchy choice.

**Overlap and amplitude.** With `n` grains overlapping on average, their sum
grows as `n` for correlated material (a held tone, grains in phase) and as
`√n` for uncorrelated (sprayed positions); normalizing by `1/√n` is a fair
compromise, and a gentle limiter after guards the correlated case.

**Synchronous and asynchronous streams.** Grains at regular intervals
(synchronous) fuse into a pitch at the grain rate when it exceeds about 20 Hz:
that is FOF and pulsar synthesis (chapter 3). Grains at random intervals
(asynchronous, a Poisson process with the given mean density, inter-onset
times drawn from an exponential distribution) make clouds with no periodicity.
A density control that moves from one to the other, a "regularity" control,
covers both.

### 4.3 Granular as an oscillator

As an oscillator, the grains read a source table: one of the engine's own
waves (a saw, a wavetable frame, a synthesized body response) or a short
buffer of synthesized sound rendered when the instrument is compiled, since
llamatron uses no samples. Two forms sound best:

- *A swarm*: many grains of a band-limited wave, each at the note's pitch with
  its own small seeded detune, start time and pan: a dense, shimmering,
  unison-like tone that differs from a stacked saw by its constant small
  movement. The repository `pichenettes/eurorack` has such a "swarm" model in
  Plaits (MIT).
- *A scrubbed table*: grains read from a long synthesized sound (a rendered
  bowed note, a choir's vowel, a noise burst through resonators) at a position
  the musician moves; holding the position freezes the sound's character at
  that moment; sweeping it plays the sound's evolution at any speed.

Aliasing: a grain read at a rate above one shifts its content up, and content
above `fs / (2r)` folds. For tables, read from the band-limited mip level for
the grain's rate (`WAVETABLES.md`). For a live buffer (the effects below) the
remedy is a windowed-sinc read whose cutoff falls with the rate, or a
half-band decimated copy of the buffer kept beside it for grains that read
faster than about 1.5.

### 4.4 Granular effects

The effects are where granular synthesis gives llamatron the most. All of them
write the instrument's output into a circular buffer of a few seconds
(allocated when the effect is made) and read grains from it.

**Granular delay.** Grains are read from a region of the buffer some time in
the past (the Delay or Position), scattered by a spray, each grain with its
pitch, reverse chance and pan; the output feeds back into the buffer for
repeats. Echoes then arrive smeared, scattered in time and stereo, and
transposed, and with feedback and a pitch of +12 each repeat climbs an octave
higher: the shimmering, rising echo. With a pitch spray of a few cents it is a
lush, diffuse chorus-delay; with long reverse grains a backwards echo.

**Freeze.** Writing into the buffer stops, and grains go on reading the last
stretch of it: the sound hangs in the air, held indefinitely, still moving
because each grain starts somewhere new. A crossfaded loop of the held stretch
is the simplest freeze but repeats audibly; sprayed grains of 50 to 200 ms
with an overlap of four or more give a seamless, breathing hold. A Freeze
toggle on a gauge's route lets a modulator or a pattern freeze on beat.

**Pitch shifting.** The classic real-time pitch shifter is two (or four) taps
reading a delay line whose delay ramps at a rate of `1 − ratio`, each tap
windowed and wrapped back when it reaches the end of its window, the taps
offset by half a window so their windows sum to one (the delay-based shifter;
SuperCollider's `PitchShift`, GPL-3.0, uses four overlapping grains with pitch
and time dispersion). Its artifact is a faint roughness at the window rate; a
50 to 100 ms window suits pads, 20 to 30 ms suits percussive sound. A better
splice chooses each new grain's start by cross-correlating against the end of
the last (WSOLA, below), which keeps periodic sounds clean. Uses: an octave
below or above added under a lead, a fifth for parallel harmony, a few cents
either way for a wide, doubled sound.

**Time stretching.** In an offline tool, stretching is the separation of the
read position's speed from the grains' playback rate: WSOLA (W. Verhelst and
M. Roelands, "An Overlap-Add Technique Based on Waveform Similarity (WSOLA)
for High Quality Time-Scale Modification of Speech", ICASSP 1993) overlap-adds
windowed segments, each chosen within a tolerance to best match the waveform
already written, which preserves periodicity; PSOLA (E. Moulines and F.
Charpentier, *Speech Communication* 9, 1990) does the same with segments
placed at pitch periods; the phase vocoder (M. Dolson, "The Phase Vocoder: A
Tutorial", *CMJ* 10(4), 1986; J. Laroche and M. Dolson, "Improved Phase
Vocoder Time-Scale Modification of Audio", *IEEE Transactions on Speech and
Audio Processing*, 1999, with phase locking) stretches in the spectral domain,
smooth on sustained sound but smearing on attacks. In a real-time effect, a
stretch can only slow down what has already been heard: the read position
falls behind the write position and must eventually jump forward. A
"slow-down" effect is therefore a granular delay whose position drifts back at
a set rate and returns with a crossfade, or a freeze whose position creeps
forward slowly: dreamy, slowed-time textures rather than true stretching.
Forward stretching (faster than real time) is possible only within the
look-ahead llamatron gives an effect by starting notes early (see below).

**Spectral freeze.** A phase vocoder (FFT size 2048, hop 512) holds the
magnitudes of one frame and resynthesizes them with phases that advance at
each bin's frequency, plus a little seeded randomness: an infinitely
sustained, perfectly smooth hold of a chord, more glassy and less grainy than
a granular freeze. `rustfft` is already a backend crate; its plans and buffers
must be made when the effect is built, never in the callback.

**Clouds and smears.** Many long grains (100 to 500 ms) at high density with
wide position spray read from the last second or two of input, with gentle
pitch spray and pan spray: any part dissolves into a diffuse cloud, like a
reverb made of the sound's own fragments. A short Feedback adds tail; a
Texture gauge moving the window from Hann to Gaussian to expodec changes it
from smooth wash to rain of particles.

**Stutter and glitch.** A granular engine with zero spray and a grain rate
synced to the beat repeats a slice, the beat-repeat of `EFFECTS_RESEARCH.md`,
section 11, with smooth windows rather than hard cuts; reverse chance and
pitch steps per repeat make the glitches musical.

**Look-ahead.** The planned tape effect's design starts every note early by
the delay's length so that a delay line costs no lateness. A granular effect
can ask for the same: with a look-ahead of `L` ms, grains can read up to `L`
ms of what is "about to" sound, so that a reversed grain can swell into a
note's attack exactly on time, and a stretch can run ahead briefly. This is
new behavior and the look-ahead would be a setting the user sees and agrees
to.

### 4.5 Open implementations to learn from

| Project | License | What to read |
| --- | --- | --- |
| `pichenettes/eurorack`, `clouds/dsp/` | MIT | a complete granular processor: `granular_sample_player.h`, `grain.h` (pre-computed window and interpolation per grain), the WSOLA pitch shifter and time stretcher (`wsola_sample_player.h`), the looping delay, the phase-vocoder "spectral" mode (`pvoc/`), a diffuser and reverb after; buffers in 8 or 16 bits as a color |
| Surge XT, its port of the same granular processor as an effect | GPL-3.0-or-later | the same algorithm inside a synth's effect slot, with parameter smoothing and tempo sync |
| Csound, `partikkel` (Brandtsegg, Johansen and Henriksen), `syncgrain`, `granule`, `sndwarp`, `fog` | LGPL-2.1 | the most complete model of every per-grain parameter, including per-grain FM, masks and synchronous to asynchronous transition |
| SuperCollider, `GrainBuf`, `GrainIn`, `TGrains`, `Warp1`, `PitchShift` | GPL-3.0 | compact granular readers and the overlapped pitch shifter |
| SoundTouch (Olli Parviainen) | LGPL-2.1 | WSOLA time stretch and pitch shift with cross-correlation splice search |
| Rubber Band Library (Chris Cannam) | GPL-2.0-or-later | phase-vocoder stretch and shift with transient handling, the open state of the art |
| Signalsmith Stretch (Geraint Luff) | MIT | a modern, compact spectral stretcher and pitch shifter |

### 4.6 Cost

| Process | Operations a sample, per instrument |
| --- | --- |
| One grain: cubic read, window table, gain and pan | 20 to 25 |
| A granular delay or cloud with 8 overlapping grains | 160 to 200, stereo |
| The same with 32 grains | 650 to 800 |
| A two-tap delay pitch shifter | 40 to 50 |
| The same with a WSOLA splice search (a correlation of 256 points every 20 ms) | about 60 to 100 averaged, in bursts |
| A phase-vocoder freeze or shift, 2048 points, hop 512, per channel | 400 to 600 |

A cloud of sixteen grains on an instrument is about half a percent of a core.
The burstiness of the correlation search and of FFT frames must be smoothed by
spreading their work across the samples of a hop (a partial FFT is not
possible, but a frame can be computed on the block it falls in, which in
llamatron's per-sample voices means making the block's frame work predictable
and bounded).

### 4.7 Pitfalls

- *Clicks*: every grain starts and ends at zero through its window; the freeze
  switch fades writing out and in over 10 ms; a moving Position is smoothed so
  that grain starts never jump all together.
- *Aliasing* when grains read faster than one (4.3); reversed and slowed
  grains are safe.
- *Feedback*: a pitch-shifting feedback loop compounds level; a soft clip, a
  DC blocker and a gain ceiling below one in the loop, as every feedback loop
  (`EFFECTS_RESEARCH.md`, 1).
- *Comb filtering*: grains of a periodic sound overlapping with small offsets
  cancel and reinforce; position spray and pitch spray of a few cents break it
  up.
- *Determinism*: every random draw (grain times, positions, pitches, pans,
  reverse) from the effect's seeded source, so an export repeats exactly.
- *Allocation*: grain pools of a fixed size (32 or 64), the buffer and the FFT
  plans made with the effect; a grain that cannot be scheduled because the
  pool is full is skipped, never allocated.
- *Denormals* in feedback buffers: `dsp::flushed`.

### 4.8 Mapping to the FX tab and the Mod Matrix

A granular effect's gauges: Position or Delay (ms, or a length of the beat
when synced, following the rule for every rate), Size (grain duration, 5 to
500 ms), Density (grains a second, or overlap), Spray (position randomness),
Pitch (semitones, stepping by semitone), Pitch Spray (cents), Reverse
(chance), Spread (stereo), Texture (window shape), Feedback, Freeze (a
toggle), Mix. Every gauge is a Mod Matrix destination of its FX block, such as
the block's Position or Freeze, so that an LFO can sweep the grains' source or
a Snail scatter them.

### 4.9 Suggested oscillator blocks

- **A swarm oscillator type**: many grains of a band-limited wave at the
  note's pitch, each with its own seeded detune, start and pan, at a density
  and spread the musician sets; a shimmering, constantly moving unison, softer
  and airier than a stacked saw.
- **A scrubbed-sound oscillator type**: grains read from a long sound
  synthesized when the instrument is compiled (from one of llamatron's own
  engines, such as a rendered bowed note or vowel), at a position the musician
  moves or a modulator sweeps; frozen moments of a sound, or its evolution
  played at any speed, pitched by the note.
- **A formant-grain mode** shared with chapter 3: synchronous grains at the
  note's pitch, windowed wave fragments whose content sets the formant; one
  engine covers FOF, pulsar and grain-formant sounds.

### 4.10 Suggested effects

- **A granular delay**: grains scattered around a delay time, with pitch,
  pitch spray, reverse chance, spread and feedback; diffuse, scattered,
  transposed and reversed echoes, climbing an octave each repeat when pitched
  up.
- **A freeze that holds the sound**: grains read from the last stretch of the
  input with writing stopped, seamless and breathing, switched by a toggle
  that a modulator or a pattern can throw.
- **A pitch shifter**: two or four windowed taps with a correlation-aligned
  splice for clean tones, a semitone gauge and a fine gauge; octaves and
  fifths under or over a part, or a few cents either way for width.
- **A pitch shifter inside a reverb's feedback**: an octave up in the tail of
  the planned reverbs, so that sustained notes bloom into a shimmering halo.
- **A cloud that dissolves a part**: dense, long, widely sprayed grains of the
  last second or two, with texture and feedback; a wash made of the sound's
  own fragments.
- **A spectral freeze**: a phase-vocoder hold of one moment, glassy and
  infinitely smooth.
- **A slowed-time texture**: a granular read whose position drifts behind the
  input and returns with a crossfade, giving the sound of time slowing without
  its pitch dropping.
- **Smooth, windowed stutters synced to the beat**, as a mode of the planned
  stutter effect, sharing the grain engine.

---

### 4.11 From the Faust libraries: pitch shifting timed to the note's own period

- **Windowed taps** (Faust's `ef.transpose_windowed`, misceffects.lib, MIT): one delay read at `P` taps sweeping a
  window of `w` samples, their phases `1/P` apart, each weighted by a Hann window of its phase and the sum scaled by
  `2/P`. Hann windows at a hop of `w/P` sum to `P/2` for any whole `P` of 2 or more, so the crossfade is exact.
- **Grains that never tear** (`ef.granular`, MIT): each grain takes its start, with a seeded scatter, at its first
  sample and keeps it, so moving the position never cuts a grain.
- **Splices a period apart** (`ef.doppler_shift`, misceffects.lib, LGPL): a ramping read reset in step with a known
  fundamental, the delay `(2 - phasor) * period` with the phasor at `f0 (ratio - 1)`, so each splice falls one period
  away and no grain-rate roughness appears.

4.4 names PSOLA, which must track the pitch. An effect in an instrument's FX slot already knows the note it plays,
so its splices can be timed to the period with no tracking at all: the Pitch Shifter's Grains mode, whose Grain rate
already offers ×½, ×1 and ×2 the playing note, is that case. Cost: two to four fractional reads and windows, 30 to 60
operations a voice. For SYN-138, SYN-31's grains and SYN-41's Skipper.

## 5. A Tape-Replay Keyboard of the 1960s, Without Samples

### 5.1 The instrument and its sound

The instrument this chapter models is a keyboard of the 1960s in which every
key has its own length of magnetic tape, a few meters long, holding a
recording of a real instrument playing that key's note: a string section, a
solo flute, a choir. Pressing a key presses its tape against a capstan that is
always turning, through a pinch roller on the key's lever, and pulls the tape
past a playback head; the recording plays for as long as the key is held, up
to the tape's end, about eight seconds later. Releasing the key lifts the
roller, and a spring draws the tape back to its start. Several sets of
recordings lie side by side across the width of each tape, and moving the
heads across chooses which is heard.

Its sound is beloved because it is real instruments made strange. Every note
is its own recording, so every note differs a little in tone, in tuning and in
the player's vibrato. Every press replays the same recording from the start,
so a key's vibrato and bow change always come at the same moment. Notes cannot
be held longer than the tape: a pad must be replayed every few seconds. The
tape and its transport add a slow, seasick wow and a fine flutter, a soft,
dark top, hiss that rises with every key held, and a mechanical thump and a
moment of the tape getting up to speed at the start of each note. The flutes
are breathy and wistful, the strings lush but slightly unsteady, the choir
ghostly: the sound of late-1960s psychedelic and progressive records and of
much later film and pop music reaching for nostalgia.

### 5.2 What must be modeled

The instrument's sound has two layers, and each needs a different kind of
synthesis:

1. *The recordings*: what each tape strip holds. Real instruments, played in a
   room, recorded through microphones onto a master tape, then copied onto the
   strips (a second generation).
2. *The playback*: the mechanism that plays a strip each time a key is
   pressed. Capstan, pinch roller, spring, head, motor, and the tape's own
   wear.

The recordings are fixed: they are the same every time a key is pressed. The
playback differs each time. This suggests llamatron's most important design
choice for this chapter.

### 5.3 The design choice: synthesizing the tapes once

Since each key's recording never changes, it need not be synthesized in real
time. When the instrument is compiled (on the thread that compiles patches,
never in the audio callback), each key's recording is synthesized once, by the
costly, high-quality models of chapters 1 and 3, through a model of a
microphone, a room and the recording chain, into a buffer: a "tape" for that
key. The real-time voice then models only the playback mechanism reading that
buffer, which is cheap. This is not sampling: nothing recorded is used; the
tape is llamatron's own synthesis, rendered ahead of time, and every render of
it is the same because its random sources are seeded by the key.

Memory and time: the strips' top was limited (5.6), so a store rate of 32 kHz
in 16 bits is ample. Eight seconds is 512 KB a key; three octaves of keys (36)
and three sources is about 55 MB, or 18 MB for the one source a patch uses.
Rendering 36 keys of eight seconds of a bowed-string section at, say, forty
times real time takes about seven seconds of the compile thread; keys can be
rendered lazily, in order of distance from middle C, with a short, simpler
stand-in until each is ready, so that a patch is playable at once. This
design, a new kind of compile-time work, is a choice for the user (5.10).

The alternative, synthesizing every note's recording live, costs a string
section of six bowed waveguides with bodies, 400 to 600 operations a voice,
and loses the property that a key replays the same performance each time
unless its random sources are seeded by the key and restarted at each press,
which is possible and which the live form would do.

### 5.4 The recorded sources

Each source is a performance, so its synthesis must include the player.

**The string section.** Three to eight bowed strings per note (chapter 1.4),
each its own player: a seeded detune of a few cents, a vibrato of 5 to 6.5 Hz
of 10 to 25 cents starting a few hundred milliseconds into the note and
growing, a bow pressure envelope with a soft, slightly uneven attack of 80 to
250 ms, and, on long notes, a bow change about two thirds of the way into the
tape, a brief dip of a few tens of milliseconds where the bow reverses. Each
player's body is a violin-family resonator bank with its own slight variation.
A cheaper, also convincing source is a band-limited saw per player with the
same envelopes and vibrato through a violin-family body of formants (chapter
3.11, the fixed-body resonance) and a little bow noise: virtual-analog strings
with real bodies. The section is recorded at a distance, so it is summed with
small time offsets (a few milliseconds, the players' spacing) before the room.

**The flute.** One player: a blown-tube model (chapter 1.5) with breath noise
rising with pressure, a breathy, slightly late attack (the "chiff", a burst of
noise and the second harmonic before the fundamental settles), breath vibrato
of 4.5 to 5.5 Hz moving loudness and brightness more than pitch, and a slow
loss of pressure toward the end of the eight seconds as the player runs out of
breath, the note thinning: that fade is part of the sound. A source-filter
flute (a sine and a little second and third harmonic, plus band-passed breath
noise gated by the envelope) is the cheaper alternative and works well under
the tape's darkening.

**The choir.** A group of four to eight singers on one vowel, "ah" or "oo"
(chapter 3.10, the choir engine): glottal sources with breath, jitter and
shimmer, each singer's formants offset slightly, vibrato of 5 to 6 Hz per
singer at its own rate, onsets spread over 50 to 150 ms. Recorded in a room,
it becomes the instrument's most ghostly sound.

**The room and the microphone.** The recordings were made in a studio: a short
early-reflection pattern (a few taps at 5 to 30 ms) and a modest decay (0.6 to
1.2 s, a small feedback delay network as `EFFECTS_RESEARCH.md`, 7.1) mixed at
a low level, then a microphone's gentle presence lift (a broad peak near 5
kHz) and low cut. The room is part of every recording and is what makes even a
flute sound "far away".

**The recording chain.** The master recording passes through the tape model of
`TAPE.md` once (record emphasis, hysteresis saturation, losses, hiss), and the
copy onto the strips passes through it a second time (`TAPE.md`, section 9, a
second generation), darker and slightly more saturated, with its own hiss. All
of this is rendered into the stored tape, so it costs nothing at play.

**Per-key individuality.** Each key's recording is a separate performance, so
each has, from its key's seed: a tuning error of up to five or ten cents, a
level difference of a decibel or two, a slightly different attack and vibrato
phase, and a few milliseconds of silence or hiss before the note starts on the
strip. Played as a chord, those differences smear the attack and give the
instrument its slightly unstable, human ensemble.

### 5.5 The playback mechanism

The real-time voice for each key is a small state machine reading its key's
buffer at a speed, through the playback head.

**The capstan and motor.** One capstan for the whole instrument, turned by a
motor: its speed sets every key's pitch and is shared, so its wow (a slow
wobble of 0.5 to 2 Hz from the capstan's eccentricity and the motor) and
flutter (6 to 20 Hz from the pinch roller and bearings) move every held note
together, the seasick unison that is so characteristic. `TAPE.md`, section 7,
gives the rates, depths and how to compose them; here the depth is generous,
wow up to 0.3% and flutter up to 0.1%. Each strip adds a little flutter of its
own (a slightly different pinch and tape tension per key), seeded per key, so
held notes beat slowly against one another as well. The motor sags when it is
loaded: each key pressed adds drag, and the speed falls a little, by a
fraction of a percent at ten keys, so that a big chord is a touch flat and the
pitch recovers as keys are released. A Pitch control on the instrument changed
the motor's speed by a few percent either way; it is the instrument's tuning
knob.

**Engaging the tape.** At a key's press, the pinch roller meets the tape, and
the tape, at rest, is pulled up to the capstan's speed over 20 to 60 ms: the
playback speed (and so the pitch) rises from zero along a smooth curve,
slightly overshooting, and the level rises with it, since a slowly moving tape
plays back quietly and dark (the head's output falls with tape speed). A
faster press engages quicker; a gentle press slower and more audibly. Model
the speed as a second-order lag from zero to the capstan's speed, its time
constant set by velocity through a shown setting, and the head's output gain
and brightness following the speed. Because the recording starts a little into
the strip, much of this rise happens on the hiss before the note, and the note
itself arrives at nearly full speed: the start is heard as a soft "scoop" more
than a slide.

**The key's mechanism.** The lever and roller make a low thump at press (a
decaying sine of 60 to 120 Hz for 20 to 40 ms with a little filtered noise,
quiet, seeded per key) and a softer one at release; and, while the tape moves,
a very faint mechanical rumble. These are physically small but make the
instrument feel mechanical; each is a level gauge, so a musician can remove
them.

**Release.** Lifting the key frees the roller: the tape stops in 20 to 80 ms,
so the note's pitch falls and its level drops as it slows, a short downward
bend often heard as a "dying" release, then the spring pulls the tape back
toward its start. Model the stop as the speed decaying to zero (a first-order
lag) with the head gain and tone following.

**Return and partial rewind.** The spring takes a second or two to bring the
tape back to the start. If the key is pressed again before the tape is back,
playback starts from wherever the tape is: the recording's attack is missing
and the note begins in mid-sustain, perhaps mid-vibrato. Rapid repeated notes
thus sound quite different from fresh ones, a characteristic of the instrument
that players learned to work with. The voice keeps each key's tape position
through its return (a position falling back at the spring's speed, which slows
as it nears the start), even after its sound has stopped: the state belongs to
the key, not the note.

**Run-out.** At the end of the strip the tape runs off the head: the note
ends, whatever the key is doing, with a short fade over 10 to 50 ms as the
recording's tail and the end of the strip pass the head, and often a small
mechanical sound. Holding the key longer does nothing. The length is a setting
(about eight seconds by default); a longer length is a departure from the
instrument's limit that a musician may want.

**The playback head.** The heads' tone: a gentle loss of top above 8 to 12 kHz
from the head gap and spacing (`TAPE.md`, section 4), a head bump of a few
decibels at 50 to 150 Hz, a little saturation if the strip was recorded hot.
The heads read several recordings side by side; a head between two positions
reads both, faintly, a mixture some players used; and a correctly placed head
still picks up a little of the neighboring track, crosstalk 30 to 40 dB down.
The crosstalk is cheap to offer once the neighboring source's tape is
rendered too.

**Hiss that follows the keys.** Each strip moving past its head adds its own
hiss, so the noise rises with the number of keys held and stops between notes.
This, more than any tone setting, makes the instrument sound like itself. The
hiss is per voice, seeded per key, shaped by the head's losses, with level
following the tape's speed.

**Wear.** Each strip ages differently: a seeded per-key degradation, a
slightly duller top, a rare, brief dropout (`TAPE.md`, section 8), a little
more flutter on a stretched strip, so that a few keys are a little worse than
the rest, as on any much-played instrument.

### 5.6 The instrument's own amplifier and controls

The instrument had a tone control (treble and bass, a gentle Baxandall-type
shelf pair, which the Shelf EQ's gentle slope provides), a volume, the head
position (source choice and blend), the pitch knob, and often a valve or
transistor amplifier with its own soft color (the existing Drive at a low
setting). Its range was under three octaves of keys, each key a recording;
llamatron plays any MIDI note, which raises a decision: render recordings for
a wider range (new performances the instrument never had), or keep the range
and transpose outside it by tape speed, which changes the tape's tone and the
note's length as a tape sped up would.

### 5.7 Open sources to learn from

There is no open model of this instrument to read. Its parts are all in the
open literature and projects already named: the bowed strings, blown tubes and
choirs of chapters 1 and 3 (STK, `pichenettes/eurorack`, Csound, Pink
Trombone, with their licenses); the tape of `TAPE.md` (its chapter 13 lists
the open tape projects, such as chowdsp's tape model under GPL-3.0); the room
of `EFFECTS_RESEARCH.md`; the speed curves of a transport are ordinary
mechanics (a mass driven by friction through a spring, a second-order lag).
The behaviors described in 5.4 and 5.5 (the length of tape, the spring
return, the partial rewind, the shared capstan and its load, the heads across
several tracks) are well documented in histories of electronic instruments and
in owners' accounts; their exact values vary from instrument to instrument and
are best set by ear.

### 5.8 Cost

| Stage | When | Cost |
| --- | --- | --- |
| A key's recording: string section of 6 bowed waveguides with bodies, room, two tape generations | compile, once a key | about 600 operations a sample of tape, eight seconds a key; seconds of the compile thread a patch |
| The same with virtual-analog players | compile | about 200 operations a sample |
| The shared capstan: wow, flutter, load sag | play, per instrument | 15 to 25 |
| A voice's transport: engage, run, release, return, run-out | play, per voice | about 10 |
| Reading the tape at a varying speed: 4-point Lagrange, or an 8-tap sinc | play, per voice | 15, or 40 |
| The head: losses and bump as two biquads, gain following speed | play, per voice | 15 to 20 |
| Hiss, thump, rumble, crosstalk | play, per voice | 10 to 25 |
| Total per voice at play | | about 60 to 120 |

At play the instrument is among llamatron's cheapest: the expensive synthesis
is done once.

### 5.9 Pitfalls

- *Aliasing* when reading faster than the stored rate: the Pitch knob and the
  transport's overshoot read the 32 kHz tape a few percent faster; the read is
  a band-limiting interpolator (an 8-tap windowed sinc) or reads from the
  stored rate up to 48 kHz with the tape's top already below 12 kHz, which is
  safe; at the speeds of a transposition outside the range, a half-band copy
  of each tape is needed.
- *Clicks*: the start from zero speed is smooth by construction; run-out
  fades; a key pressed during its release does not jump the read position, it
  re-engages the moving tape from where it is; a voice stolen mid-note fades
  in 5 ms.
- *Memory*: the tapes are allocated by the compile thread and handed to the
  callback whole, as patches are swapped; the callback never allocates or
  frees one. When a patch is replaced, the old tapes are freed off the
  callback.
- *Lazily rendered keys*: a key not yet rendered plays its stand-in; the swap
  to the real tape happens at the key's next press, never during a note.
- *Determinism*: every random source of the recordings is seeded by key and
  source, and of the playback by key and note; the shared wow by the
  instrument; so every export repeats.
- *Nothing hidden*: the motor's sag, the partial rewind, the run-out, the
  velocity to engage time and the thumps are each a setting shown on the
  instrument's page, with their way out; none is a hidden adjustment.

### 5.10 Mapping to an instrument's tabs

The Oscillators tab holds the engine: Source (strings, flute, choir), Head
Position (with blends between tracks), Tape Length, Engage (start time, with
its velocity amount), Return (the spring's time), Motor Load, Wow, Flutter,
Tape Wear, Hiss, Thump, Crosstalk, and the range choice of 5.6. The filter is
left open or used as the tone control's companion; the amp's Env 1 is the
key's gate, kept fast, since the tape's mechanism shapes the start and end.
Effects: the Shelf EQ for the tone controls, Drive for the amplifier, and the planned
reverb. Mod Matrix: `Osc / Wow`, `Osc / Head Position` (sweeping between
recordings), `Osc / Pitch` for vibrato across every key at once like a motor
being pushed.

### 5.11 Suggested oscillator blocks

- **An engine in which each key plays its own length of tape synthesized when
  the instrument is compiled**, holding a string section, a flute or a choir
  made by llamatron's own bowed-string, blown-tube and choir models through a
  modeled room and two generations of tape, each key a separate seeded
  performance; with the transport of each key (engagement scoop, release
  slowdown, run-out after a set length, spring return with partial rewind),
  the shared capstan's wow and flutter sagging under many keys, the head's
  tone and crosstalk, hiss rising with the keys held, and the key's thump. It
  sounds like the late-1960s tape keyboard without using a note of its
  recordings.
- **The same engine's live form**, synthesizing each recording as it plays
  with its random sources seeded per key and restarted at each press, for when
  compile-time rendering is not wanted: costlier, with no memory.
- **The playback mechanism as an oscillator wrapper for any engine**: the tape
  transport, run-out, wow and head applied to the output of any other
  oscillator type per voice, so that a Basic saw or a choir is "played from a
  tape strip"; a quick route to the character before the full engine exists.

### 5.12 Suggested effects

- **A shared-capstan wow and flutter with load sag**, as an addition to the
  planned tape effect: the delay read moved by a shared capstan whose speed
  falls a little as more notes are held, giving any polyphonic instrument the
  tape keyboard's chord-dependent drift.
- **Hiss that follows the notes**, an addition to the planned tape effect:
  noise whose level rises with the number of sounding voices and stops between
  notes, shaped by the head's losses.
- **A second-generation tape color**, the planned tape effect run twice in
  series with its own settings per pass (`TAPE.md`, section 9), darker and
  more saturated, the sound of a copy of a copy.

---

## 6. The Five Compared

### 6.1 What each adds that llamatron lacks

| Kind | What it adds | Cost a voice | Oscillator blocks it suggests | Effects it suggests |
| --- | --- | --- | --- | --- |
| Waveguides | Sounds that respond to how they are played and live while held: plucks, bows and breath; the realism of acoustic instruments at almost no cost | 30 to 90 | a shared waveguide core; plucked string with synthesized body; bowed string with pressure and speed; blown tube with register and reed; bowed or struck bars; a Karplus-Strong type for Basic | tuned string resonator; feedback sustain; resonant tube |
| Scanned synthesis | A timbre that moves by itself, physically, under gesture: a self-sweeping wavetable no other engine gives | 30 to 180 | a scanned mass-string oscillator; the same driven by audio; a mass network as a modulator | a timbre-shaking resonator (experimental) |
| Formants | Voices, vowels and bodies independent of pitch; the warmth of a real glottal source; the planned choir | 20 to 250 | glottal-pulse oscillator; formant-grain oscillator; choir engine; vocal-tract tube engine | vowel filter; fixed-body resonance; envelope-following talking filter |
| Granular | Separation of pitch from time: freeze, clouds, shifting, scattered echoes; llamatron's effects chain has none of this today | 20 a grain; 160 to 800 an effect | swarm oscillator; scrubbed-sound oscillator; formant-grain mode | granular delay; freeze; pitch shifter; shimmer in a reverb; cloud; spectral freeze; slowed-time texture; windowed stutters |
| Tape-replay keys | A beloved vintage instrument rebuilt from llamatron's own synthesis, and a new architecture: synthesis rendered once at compile, mechanism modeled at play | 60 to 120 at play | the per-key tape engine; its live form; the playback mechanism as a wrapper | shared-capstan wow with load sag; hiss that follows the notes; second-generation tape |

### 6.2 An order to build them in

1. **Waveguides first.** Three planned engines (Pluck, Strings, Pipe) wait on
   them, they share one core, they are the cheapest of the five, and chapter
   5's strings and flutes need them. The tuned string resonator effect follows
   from the same core at little cost.
2. **Formants second.** The planned Choir waits on them; the vowel filter is
   the most broadly useful single effect in this research, usable on every
   engine; and chapter 5's choir needs them. The glottal oscillator reuses the
   band-limited tables of `WAVETABLES.md`.
3. **Granular effects third.** They fill the largest gap in llamatron's
   effects chain (nothing today separates pitch from time or holds a sound),
   and they build on the delay-line infrastructure the MultiTap and the
   planned tape effect already establish. The pitch shifter, freeze and
   granular delay come first; the phase-vocoder forms and the granular
   oscillators after.
4. **The tape-replay keyboard fourth.** It depends on the first two for its
   sources and on the planned tape effect for its playback color, and it
   brings a new architecture (rendering at compile) that the user must agree
   to. Its mechanism wrapper can come earlier, alone, as a taste of the
   character.
5. **Scanned synthesis last, or whenever there is room.** It is
   self-contained, novel and moderately cheap, but niche: it depends on
   nothing and nothing depends on it, so it can slot in at any time the user
   wants a new kind of evolving pad.

### 6.3 Decisions this research leaves for the user

- Whether the waveguide engines' exciter pressure follows Env 1 (a new fixed
  connection) or a default Mod Matrix route (1.9).
- Whether a scanned network is per note, per instrument, or a choice (2.5).
- Whether a granular effect may ask for look-ahead by starting notes early, as
  the planned tape effect does (4.4).
- Whether the tape-replay engine renders its tapes at compile time, live, or
  offers both (5.3), and whether it keeps its instrument's limited range or
  renders a wider one (5.6).
- Every name a person would see, for every proposal above.
