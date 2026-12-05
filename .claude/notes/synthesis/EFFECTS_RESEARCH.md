# Effects for a Real-Time Synthesizer

A chapter on the time-based, modulation, space, tone and lo-fi effects a synthesizer carries in its effect chain:
delay-line infrastructure, chorus, ensemble, flanger, phaser, tremolo and auto-pan, the rotary speaker, algorithmic
reverbs (Schroeder and Moorer, feedback delay networks, the Griesinger-Dattorro plate, the 1980s studio-reverb style),
the spring reverb, tape echo, telephone and radio color, stutter and beat repeat, equalisers, a multiband "spectral"
band filter, a wandering-delay "variance" effect, compressors and the variable-gain tube compressor, the character
stages of a mixer (tubes, transformers, class-A amplifiers), and pan, width and summing. Each section gives what a musician hears, the principle, the
algorithm with its constants, the open implementations that realize it (with licenses), the cost per sample, and the
hazards in an audio callback that must not allocate or lock. Tape saturation, wow and flutter are treated in
`TAPE.md`; delay lines, multi-tap delays and the bucket-brigade device at more length in `DELAYS.md`.

## 1. Delay-Line Infrastructure

Nearly every effect here is a delay line read in some way, so the line's quality decides theirs.

- **Storage.** A circular buffer of a power-of-two length, indexed with a mask, allocated when the effect is built.
  Single-precision storage is ample; 16-bit storage halves memory and is itself a color (`pichenettes/eurorack`,
  `clouds/dsp/fx/` stores its reverb in 16 bits at 32 kHz).
- **Fractional reads.** A modulated delay must read between samples:
  - *Linear interpolation*: two reads, one multiply-add. It low-passes the signal slightly by an amount that depends on
    the fraction, so a modulated read gains a faint, moving dullness; fine for chorus at long delays.
  - *Cubic (Hermite or Lagrange third order)*: four reads, about ten operations; flat to well above 10 kHz. The usual
    choice for flangers and short modulated delays.
  - *First-order all-pass interpolation (Thiran)*: flat magnitude, but its state makes it unsuitable when the fraction
    jumps; good for fixed fractional tunings (a string's length) rather than modulation.
  - *Windowed sinc*: 8 to 32 taps from a precomputed table indexed by fraction; transparent, used where pitch-shifting
    reads must be clean (Surge's `sst-basic-blocks/dsp/SSESincDelayLine.h`, GPL-3.0-or-later; the rotary speaker of
    `sst-effects`).
- **Modulation and pitch.** Reading a delay whose time changes at a rate `dτ/dt` shifts pitch by the ratio
  `1 - dτ/dt`. A sinusoidal delay modulation of depth D seconds (peak) at frequency fm gives a peak pitch deviation
  ratio of `2π fm D`: 1 ms at 1 Hz is 0.0063, about 11 cents; 3 ms at 0.5 Hz is about 16 cents. This one formula sizes
  every chorus, vibrato and wandering delay.
- **Feedback safety.** A soft clip (tanh or rational) and a DC blocker inside every feedback loop keep a mis-set loop
  bounded; a gain ceiling below 1 (0.9 to 0.98) keeps feedback from running away.
- **Stereo.** A mono instrument's chain can stay mono until its first stereo effect; from there every effect processes
  two channels. Most stereo modulation effects are a mono delay line read at two modulated taps in antiphase or
  quadrature, so the second channel costs only a read.

## 2. Chorus

### 2.1 What it is

One voice is copied, the copy delayed by 5 to 30 ms and its delay swept slowly, then mixed back: the slight pitch and
timing difference makes one player sound like several. Depth of 1 to 5 ms, rate 0.1 to 3 Hz; slower and deeper is
lusher, faster is warble. Jon Dattorro's "Effect Design Part 2: Delay-line modulation and chorus" (JAES 1997) is the
foundational text: it covers the interpolation choices above, the "white chorus" with feedback, and a crucial detail,
that feedback taken from a fixed center tap rather than from the modulated read keeps the feedback path from
compounding the pitch modulation into a seasick wobble.

### 2.2 Multi-voice choruses

- Two to eight voices, each a read of one delay line at its own base delay and LFO phase (evenly spaced phases, such
  as 0, 120 and 240 degrees for three), alternating left and right for stereo width.
- **Vital** (`mtytel/vital`, GPL-3.0): up to 16 voices in stereo pairs, each voice's delay a blend between two delay
  settings, an LFO per pair, a feedback path and a band-limiting filter on the wet signal.
- **Surge XT / sst-effects** (GPL-3.0-or-later): a multi-voice chorus with per-voice panning and sinc-interpolated
  reads.
- **Airwindows** (`airwindows/airwindows`, MIT): several small choruses and ensembles, readable and characterful.

### 2.3 The bucket-brigade character

The classic analog choruses of the 1970s and 1980s use a bucket-brigade device (BBD): a chain of capacitors passing a
sample along at a clock rate set by the modulation, so the delay is `N / (2 f_clock)`. Their sound comes from the
anti-alias and reconstruction filters around the chip (steep low-passes around 8 to 10 kHz, moving relative to the
clock), the clock's own aliasing at long delays, a compander's breathing, and a little noise. Holters and Parker ("A
combined model for a bucket brigade device and its input and output filters", DAFx 2018) give the efficient model:
the input and output filters expressed as parallel complex one-poles evaluated at the clock instants, the delay line
running at the clock rate. `chowdsp_utils`, module `chowdsp_dsp_utils/Delay/BBD` (GPL-3.0) realizes it. Cost: a
handful of complex one-poles per clock tick plus bookkeeping, roughly 40 to 80 operations a sample for a stereo pair.

### 2.4 The string ensemble

The 1970s string machines run their divided-down saws through an "ensemble": three BBD lines whose delays are swept
by two LFOs mixed, a slow one near 0.6 Hz and a fast one near 6 Hz, at three phases 120 degrees apart, the three lines
summed into two outputs. The fast component gives shimmer, the slow one the wide drift. Cheap: one line, three reads.

### 2.5 Cost and hazards

A three-voice stereo chorus with cubic reads: about 3 x 12 operations a sample plus the LFOs (control rate). Hazards:
linear interpolation's moving dullness at short delays; modulating feedback paths; clicks if delay jumps when a tempo
or depth changes abruptly (smooth the delay target).

### 2.6 What separates a fine chorus from a plain one

The choruses that engineers kept in their racks differ from a textbook
modulated delay in a few choices, each small and each audible:

- **The pitch offset is constant, not swinging.** By section 1's formula
  the pitch shift is the slope of the delay. A sine sweep has a slope that
  swings through zero, so the copy's detune swells and vanishes twice a
  cycle and the ear hears the wobble. A triangle sweep has a constant
  slope: the copy sits a fixed few cents flat, then a fixed few cents
  sharp, and what is heard is a second, steady voice. The triangle's
  corners, where the pitch jumps from flat to sharp, are rounded over 5 to
  10% of the cycle (a triangle through a one-pole, or a parabola joined at
  the corners) so that the turn is not heard as a tick. For a depth `D`
  peak and rate `fm`, the triangle's detune ratio is `4 fm D`: 1.5 ms at
  0.5 Hz is 0.003, 5 cents each way.
- **Two lines in antiphase, crossed.** One line's delay rises while the
  other's falls. Left carries the dry sound plus the first line less a
  share of the second; right the mirror. Because the two copies always
  move oppositely, their sum has no net pitch movement, and the inverted
  share widens the image without the hole in the middle that a plain
  left-wet, right-wet pair leaves. Summed to mono the inverted shares
  cancel only each other, never the dry sound.
- **The bass stays dry.** The wet path is high-passed at 150 to 300 Hz
  before the mix, so the low end is not smeared or thinned by the comb and
  stays centered; the audible chorus is all above it.
- **Slow and shallow, several at once.** Rates of 0.2 to 0.6 Hz and depths
  of 0.5 to 2 ms on a base of 8 to 15 ms; "more" is a second pair at
  another rate, not a deeper sweep.
- **Band-limited copies.** The wet path through the bucket-brigade model
  (2.3), or at least through its filters: a copy duller than the original,
  rolled off from 8 to 10 kHz, sits behind the dry sound instead of
  competing with it, and a few percent of soft saturation in the line
  keeps it from sounding like a digital double.

Cost: two lines, four reads with cubic or sinc interpolation, two filters:
40 to 80 operations a sample for a stereo output; with the full
bucket-brigade model, 2.3's figure.

### 2.7 A widener whose wet sound is pure side

Faust's stereo expander (misceffects.lib, MIT) adds its wet sound to the left and subtracts it from the right, so the
mono sum is exactly the dry sound: a widening that vanishes in mono rather than combing. Its wet sound is the mono
sum through a few fixed taps, each multiplied by a slow sine in quadrature with the others, so that each frequency
becomes two sidebands a fixed fraction of a hertz to either side, with no carrier: a detune by a constant number of
hertz rather than a ratio, so low notes chorus as much as high ones. The structure serves SYN-106's ensemble and
SYN-48's stereo; its taps' times, the sines' rate and its levels would be llamatron's own, chosen by ear, not
Faust's. About 30 operations a sample.

## 3. Flanger

A delay of 0.1 to 10 ms mixed with the dry sound makes a comb filter with notches at odd multiples of `1/(2τ)`;
sweeping τ sweeps the notches, the jet-plane whoosh. Feedback (positive or negative, up to ±0.95) sharpens the comb
into resonant peaks; negative feedback moves the peaks to odd harmonics of `1/(2τ)` and sounds hollower.

- **Through-zero flanging** imitates two tape machines, one passing the other: the dry path is itself delayed by a
  fixed offset (say 5 ms) and the wet delay sweeps from below to above it, so the comb passes through zero delay and
  the cancellation is total for an instant. Needs a delayed dry path, so it adds latency equal to the offset.
- **Interpolation matters more than in a chorus**: the comb's notches are deep only if both paths are equally bright,
  so cubic or sinc reads are the norm.
- **Open:** `sst-effects/Flanger.h` (GPL-3.0-or-later, read for this chapter): four combs a channel, LFO phases spread
  evenly, LFO shapes including a smoothed sample-and-hold, voices spaced in pitch so that the combs can form chords
  (an "arpeggio" mode that steps the comb pitches), feedback with high-frequency damping.
- **Cost:** 15 to 25 operations a sample a channel.

## 4. Phaser

A cascade of first-order all-pass filters shifts phase without changing level; mixed with the dry signal, the
frequencies where the cascade's phase reaches odd multiples of 180 degrees cancel. N stages give N/2 notches; sweeping
the all-passes' break frequency (exponentially, over two to four octaves, by an LFO at 0.05 to 5 Hz) sweeps them.
Feedback from the cascade's output to its input sharpens notches into peaks.

- **Spacing.** All stages at one frequency give harmonically unrelated, closely bunched notches (the classic four- and
  six-stage pedals). Spreading the stages' frequencies spreads the notches and sounds more like a flanger.
- **Analog character.** The pedal phasers use JFETs or OTAs as variable resistors; a JFET's resistance depends on its
  drain-source voltage, so loud signals shift the notches (a level-dependent wobble), and its control law is
  nonlinear, so the sweep lingers at one end. Modeled by warping the LFO and adding a small signal-dependent term to
  the break frequency.
- **Modulation-safe stages.** A one-pole all-pass in zero-delay form (`y = 2 lp(x) - x` with a TPT low-pass) stays
  smooth under fast sweeps.
- **Open:** `sst-effects/Phaser.h` (GPL-3.0-or-later, read for this chapter): stages are biquad all-passes whose
  centers are spread as `2^((i+1) 2/N)` around the center, a sharpness control on Q, stereo LFO offset, feedback scaled
  by 0.95, and a tone low-pass and high-pass on the wet path; Vital's `src/synthesis/effects/phaser.cpp` (GPL-3.0);
  the Faust library's phaser functions (license per function, noted in each).
- **Cost:** 4 to 12 stages of 3 to 5 operations, about 20 to 60 operations a sample a channel.

## 5. Tremolo and Auto-Pan

- **Tremolo.** Gain multiplied by `1 - depth (1 - lfo)/2` with an LFO from 0 to 1. Amplifier tremolos are not
  sinusoidal: the bias-modulated tube tremolo is slightly asymmetric; the optical tremolo lights a photocell, giving the
  vactrol's fast-on, slow-off shape, a softer, throbbing pulse (the cell model of `QUALITY_RESEARCH.md`, section 8).
- **Harmonic tremolo.** A crossover (around 500 Hz to 1 kHz) splits the signal; the low and high bands are amplitude
  modulated in antiphase and summed, giving a phasey, rotating pulse rather than a level change.
- **Auto-pan.** A mono source placed by an LFO with a constant-power law: `L = cos(θ)`, `R = sin(θ)`, θ swept over 0 to
  π/2; the quadrature oscillator gives both at once. Tempo-synced rates and a shape control (sine to square, with a
  slew so the square does not click).
- **Cost:** a few operations a sample.

## 6. The Rotary Speaker

### 6.1 What it is

A cabinet with a rotating horn for the treble and a rotating drum (a baffle in front of a downward-facing woofer) for
the bass, split by a passive crossover near 800 Hz. As each rotor turns, its sound comes closer and goes away
(Doppler pitch shift), points toward and away from the listener (amplitude and spectral modulation) and reflects off
the cabinet and room. Two speeds, slow ("chorale") and fast ("tremolo"); on switching, the light horn reaches its new
speed in about a second, the heavy drum in several seconds, and this acceleration, the sound sweeping up through
speeds, is the gesture players use. A tube amplifier in the cabinet is often overdriven.

### 6.2 The physics and its literature

Smith, Serafin, Abel and Berners ("Doppler simulation and the rotating loudspeaker", DAFx 2002) model each rotor as a
moving source read from a delay line whose length follows the source-to-microphone distance, with an angle-dependent
filter for the horn's directivity. Herrera, Hanson and Abel ("Discrete time emulation of the rotating loudspeaker",
AES 2009) refine the directivity as a time-varying FIR. The essential parts:

- **Crossover.** A second-order low-pass and high-pass near 800 Hz.
- **Doppler.** For a rotor of radius r spinning at angular velocity ω and a microphone at distance d, the path length
  is `sqrt(d² + r² - 2 d r cos(ω t))`; the delay is that over the speed of sound. Horn radius around 0.15 to 0.2 m.
- **Amplitude and directivity.** The horn is a directional source: level and brightness peak when it faces the
  microphone. The drum is a baffle, its modulation more amplitude than pitch.
- **Reflections.** Several delayed, filtered copies (cabinet walls) at their own Doppler phases thicken the sound.
- **Inertia.** Each rotor's speed approaches its target exponentially with separate time constants for speeding up and
  slowing down.
- **Two microphones** (left and right, at an angle) give the stereo spread; mono is their sum.

### 6.3 The open implementation read for this chapter

`setBfree` (`pantherb/setBfree`, `b_whirl/whirl.c`, GPL-2.0-or-later), the most complete open model:

| Rotor | Slow | Fast | Speed-up time constant | Slow-down time constant | Radius |
| --- | --- | --- | --- | --- | --- |
| Horn | 40.32 rpm | 423.36 rpm | 0.161 s | 0.321 s | 0.192 m |
| Drum | 36.0 rpm | 357.3 rpm | 4.127 s | 1.371 s | 0.220 m |

Microphone distance 0.42 m, speed of sound 340 m/s. The horn's path is shaped by a low-pass at 4.5 kHz and a low shelf
at 300 Hz (both cut 30 dB), the drum's by a high shelf at about 812 Hz cutting 39 dB, a crossover made of shaping
filters rather than a textbook split. Doppler is precomputed as tables of displacement against angle from the geometry;
each rotor writes into delay buffers at fractional positions (spacing plus displacement), with six reflection paths a
rotor (horn spacings 12, 18, 53, 50, 106 and 116 samples; drum 36, 39, 79, 86, 123 and 116), each with a first-order
filter, and a five-tap directivity response for the horn after the Smith et al. paper. Speed updates once a block by
`1 - exp(-1/(rate_blocks τ))`. A small leakage of the dry signal (0.15 x 0.7) reaches both outputs. Stereo comes from
the microphone angle and a width control.

`sst-effects/RotarySpeaker.h` (GPL-3.0-or-later, read for this chapter) is lighter: a mono sum through a selectable
drive with gain compensation, an 800 Hz split and a further 200 Hz split (the lowest band left unmodulated), the horn
band read from a sinc-interpolated delay with a base of 1.8 ms scaled by a Doppler amount and the left and right
distances from a quadrature LFO, horn tremolo of `(1 - a) + a dot` with `a = 0.6 tremolo`, the drum band amplitude
modulated, no inertia model (speed changes are smoothed only).

### 6.4 llamatron's voicing and crossover

The horn's own voice is not flat: the measured average response (Smith et al., Figure 12) has little below about
500 Hz, a band of narrow peaks from 1 to 4 kHz, and a steep fall above about 6 to 7 kHz, which also keeps an overdriven
amplifier's top harmonics from fizzing. llamatron's figures are its own, after that shape: a second-order high pass at
500 Hz, peaks of +4, +3 and +2 dB at 1.2, 2.4 and 3.6 kHz (Q 2, 2.5 and 3, the bilinear peaking section), and a
fourth-order Butterworth low pass at 6 kHz; through a stopped cabinet 12 kHz comes out more than 24 dB under 4 kHz. The
woofer's voice is a fourth-order low pass at 1 kHz and a +2.5 dB box resonance at 100 Hz (Q 1.5).

The crossover is a second-order Linkwitz-Riley pair at 800 Hz (each half Q 0.5, the high half's polarity reversed), so
that the two halves sum flat. Two second-order Butterworth halves summed in phase dig a notch at the crossover, and an
eighth-order split, steep "so that the rotors share few tones", removes the octave round 800 Hz that both rotors carry
at once in the cabinet, each turning its own way. With the shared octave, a tone there dips where the two rotors'
copies meet, as in the cabinet; the measure that no tone is lost is that, over the turns, the two together are not more
than 3 dB under each heard alone with their powers added, and that no tone stays 12 dB under its own average for more
than a tenth of the time. Against a stopped cabinet the turning average falls by up to 3 dB at the shared octave, since
two copies that add in phase at rest add by power when they turn: that is physics, not a lost tone. The woofer's top
fell from second to fourth order at 1 kHz to keep the drum from crossing the horn's dips at 1.2 kHz.

### 6.5 llamatron's directivity, drum and leak

The measured horn's angle-dependent weight is nearly flat round the back and rises within about 40 degrees of the
axis to about three times the level off it (Smith et al., Figure 8): a bump once a turn on a floor, which carries
harmonics of the rotation rate where a raised cosine carries one. llamatron raises its facing, `(1 + cos)/2`, to a
power: the horn's level is `0.4 + 0.6 f^2` and its brightness, a crossfade from a copy dulled by a one-pole at
2.5 kHz, follows `f^4`, so that its highs fall away faster than its lows as it turns, the beam narrowing with pitch;
the horn heard alone swings more than 6 dB further at 5 kHz than at 1 kHz. A first try dulling from 1.8 kHz kept 2 kHz
deep for too long a share of the turn.

The drum is a port too large for bass to aim or bend: its level `0.55 + 0.45 f`, a wide throb, dulled from 400 Hz as
it turns away, and its Doppler moved by a quarter of its radius, 0.055 m, so that at the fast speed it bends a note
by under 15 cents where the full radius bent it by about 41, which reads as out of tune on bass.

A tenth of the horn's band leaks from the driver straight out, unturned, about 20 dB down, as the measured responses'
part that does not depend on angle shows; it keeps something steady in the image while the horn faces away.

The test that no tone is cancelled compares, at each moment, the two rotors together against each heard alone, their
powers added: a horn turned away is quiet in its highs by its narrow beam, which is directivity, not cancellation.

### 6.6 llamatron's rotors as machines

The first-order approach to a speed with separate constants up and down (setBfree's) is the start. A belt slips under
the motor's full torque, so a speed-up first climbs at a bounded rate, a straight ramp, before it eases in: llamatron
caps each step's change at a torque, 20 turns a second a second for the horn and 0.9 for the drum, so that the horn
reaches fast in about half a second and the drum in several. A rotor told to stop coasts on friction alone (1.2 s for
the horn, 5 s for the drum, against slow-downs of 0.32 s and 1.37 s where the slow motor brakes), then creeps at a
quarter turn a second, the way it turns, to rest facing forward between the microphones, as a braked cabinet's horn
does, so that a stop never leaves the sound dull; its last step is no longer than a creeping step, so nothing jumps.

Each instrument's cabinet is a unit of its own, seeded by the instrument: each rotor's speeds up to 2% off the book's,
a slow wander of its speed (a random walk of 0.05% a control step pulled back by 0.2% of itself, about half a
percent) and a once-a-turn ripple of 1% of its speed, a belt's seam or a rotor out of balance, doubling while it changes
speed; a rotor that does not start stopped starts at a seeded angle. Nothing draws from the clock, so every export
repeats. Acceleration scales every time and the torque by a power of 4 from its middle: four times quicker at its top,
four times slower at its bottom. Drum speed keeps the drum with the horn, slow whatever the horn does, or stopped, the
well-loved registration of a horn changing speed over a still or slow drum.

The drum's microphones stand at a third of the horn's angle, as engineers place a pair on the horn and the drum's
closer in, so that at full Width the bass stays near the middle while the treble spreads: a 300 Hz tone's two sides
never differ by more than 3 dB as the drum turns.

### 6.7 llamatron's reflections and the cabinet's diffuse box

The many copies of the horn, each reaching the microphones by its own path with its own Doppler phase, are where the
cabinet's chorus comes from (Smith et al., DAFx 2002), so the reflections are loud: the horn's four at 0.4, 0.3, 0.25
and 0.2 of the direct sound (-8 to -14 dB). Each sees the rotor from a wall fixed in the cabinet, at the uneven angles
70, 155, 205 and 290 degrees from the front, so that their pitch movements spread apart; a wall belongs to the
cabinet, so both microphones hear the same walls, and an image in a wall stands farther off than the rotor and swings
only 0.7 of the direct path's Doppler. Each microphone reaches each wall by a fixed path of its own (the measured
delays, mirrored for the left microphone), so microphones standing together at no Width hear the reflections alike.
Each reflection passes a one-pole of its own, at 4, 3, 2.4 and 1.8 kHz, darker for the longer paths. The drum's
reflections all sit at the quiet end, 0.2: at the bass's long wavelengths a reflection adds no chorus and only pulls
the two sides apart. Measured at full Width, a 300 Hz tone's sides stand on average 2.6 dB apart and a 3 kHz tone's
8.9 dB.

Loud reflections notch a single held tone for moments as the horn turns: through the horn alone, a 1 kHz tone's level
spans 22 dB from its deepest notch to its peak, 13.5 dB between its tenth and ninetieth percentiles. These notches are
held by the test that no tone is cancelled (none deeper than 12 dB for more than a tenth of the time, against the
rotors heard apart); the horn's beam is measured on its direct sound alone, where a 5 kHz tone still swings more than
6 dB further than a 1 kHz tone.

Behind the reflections stands the cabinet's own small diffuse box, fed by what both rotors send after their Doppler,
so that its tail is made of pitch-shifted sound: four lines of 2.3, 3.7, 5.9 and 8.3 ms, mixed by a Hadamard matrix
scaled by a half to be lossless, each scaled to fall 60 dB in 0.09 s and darkened in its loop by a one-pole at 5 kHz.
Each line takes the feed scaled by the square root of one less its loop gain squared, so that its echoes add up to the
feed's own power, and each side's two lines are summed at the square root of a half; over 1 to 4.75 kHz the box adds
no level on average. The feed is darkened by the same one-pole and has its bass taken out by two first-order steps at
400 Hz, since a box this small holds no diffuse bass: at 100 Hz the box is more than 22 dB down. Distance sets how much
of the reflections and of the box the microphones hear, the reflections from 0.6 to 1.2 of their levels and the box
from 0.15 to 0.6, so that near is dry and throbbing and far is wide and calm. A first build, whose box took its feed
whole and summed its lines plainly, gained up to 9 dB in the bass and pulled a 300 Hz tone's sides 10 dB apart.

### 6.8 llamatron's amplifier in stages

The cabinet's growl is intermodulation in a tube amplifier pushed past its clean range, and it comes before the
crossover, so a bass note moves the treble's distortion. llamatron's amplifier is four stages. The Drive setting sets a drive
from 0.4 to 14, rising with its square; the preamp takes the drive to the power 0.7 and the push-pull stage the rest.

- **The preamp** is a tanh leaning one way, `tanh(d x + 0.18) - tanh(0.18)`, for even harmonics.
- **A tilt** between the stages takes a fifth of what lies under a one-pole at 300 Hz away, as a coupling capacitor
  thins the lows a little before the power stage.
- **The push-pull stage** is the soft limit `x(27 + x²)/(27 + 9x²)`, symmetric for odd harmonics and firmer than the
  tanh, read within a headroom `h` as `h f(x / h)`.
- **The supply** sags: a follower of the output's level, loading in 30 ms and recovering in 100 ms, lowers `h` by up to
  2 dB (`h = 1 - 0.2057 s`), so a loud held chord's level dips over its first moments and comes back after a rest
  (measured: down more than 0.5 dB after 0.3 s, back within 0.3 dB after 0.6 s of silence).
- **The output transformer** is a first-order low cut at 40 Hz whose corner rises by up to its own value as the supply
  loads, so loud low notes thin.

Both curves run at twice the rate, between a pair of the shared halfbands, each averaged over its span by its
antiderivative. A 5 kHz tone at full Drive keeps its stray tones at -49.5 dB, where the one tanh at the rate let them
up to -20.1 dB; at 60% Drive, -60.2 dB against -29.0. Under 6 kHz, where the horn passes them, the figure at full
Drive moves only from -54.3 to -56.7 dB, of which about 3 dB is the sag's own movement of the headroom (-60.1 dB with
it held still), the breathing asked for. Two notes a fifth apart, 220 and 330 Hz, make a difference tone at 110 Hz
that is more than 10 dB louder against the lower note at full Drive than at 10%. The sag's state and the
transformer's are carried across an edit with the rotors'.

### 6.9 The horn's direct sound read finely

The cubic Hermite through four samples reads a delay that swings as the fast horn's does (12 samples, swinging 6.5,
seven times a second) truly at low tones but not high ones: against the exact delayed tone it strays by -73.4 dB at
2 kHz, -47.5 dB at 5 kHz and -29.6 dB at 9 kHz. The horn's two direct paths are therefore read by a seventh-order
Lagrange polynomial through eight samples, three newer than the one the read falls on and four older. Each point's
weight is the product of the read's distances to the other seven points over that point's divisor (the product of
its own distances to them: -5040, 720, -240, 144, -144, 240, -720, 5040 for the points from newest to oldest), worked
out by a running product from the newer end and another from the older, about 50 operations a read. It strays by
-155.3, -92.3 and -53.4 dB at the same three tones; at 9 kHz the horn's own fall above 6 kHz, about 14 dB there, brings
it near -67 dB of the band the horn passes. A six-point read reached only -71.5 dB at 5 kHz and -42.1 dB at 9 kHz.
The reflections and the drum keep the cubic: the reflections are darkened by their one-poles, and the drum carries
nothing above about 1 kHz. The shortest path is three samples, so the fine read always has its three newer ones.

### 6.10 Cost

Horn: two fractional reads (left, right) with cubic or sinc interpolation, plus reflections; drum: two reads;
crossover and directivity filters; the drive. About 60 to 150 operations a sample for a stereo output, more with
reflections. The geometry can be tabulated by angle so that no `sqrt` or `cos` runs per sample.

## 7. Algorithmic Reverbs

### 7.1 Principles

Välimäki, Parker, Savioja, Smith and Abel, "Fifty years of artificial reverberation" (IEEE TASLP 2012) surveys the
field. A room's response has early reflections (sparse, the first 50 to 100 ms) and a late tail (dense, exponentially
decaying, frequency-dependent decay). An algorithmic reverb builds the late tail from recirculating delays and
all-passes whose echo density grows quickly, with a low-pass in each loop so that highs die first.

- **Schroeder (1962) and Moorer (1979).** Parallel feedback combs (each with a one-pole low-pass in its loop, Moorer's
  addition) followed by series all-passes. **Freeverb** (by Jezar, public domain): eight parallel low-pass
  combs at 1116, 1188, 1277, 1356, 1422, 1491, 1557 and 1617 samples (44.1 kHz), four series all-passes at 556, 441,
  341 and 225 with gain 0.5, the right channel's lengths 23 samples longer for decorrelation; room size sets the
  combs' feedback, damping their low-passes. Freeverb3 (GPL-2.0-or-later) extends it with many algorithms.
- **Feedback delay networks** (Jot and Chaigne, "Digital delay networks for designing artificial reverberators", AES
  1991; Stautner and Puckette 1982). N delay lines whose outputs mix through a lossless (orthogonal) matrix back into
  their inputs, each with an absorption filter set so that every line decays at the same rate in dB per second
  (`gain = 10^(-3 delay / T60)` at each frequency). A Hadamard or Householder matrix mixes N lines in `N log N` or `2N`
  operations. Mutually prime lengths avoid coincident echoes. Vital's reverb (`mtytel/vital`, GPL-3.0, read for this
  chapter) is a 16-line network with an all-pass in each line (feedback 0.6), lines modulated by a chorus LFO,
  low and high shelves in the loop, and a size control scaling lengths by powers of two.
- **Nested all-pass loops (Griesinger, Dattorro).** A loop ("tank") of all-passes and delays fed by a diffuser; output
  taps read from many points of the tank. See 7.2.

### 7.2 The Griesinger-Dattorro plate

Jon Dattorro, "Effect Design Part 1: Reverberator and other filters" (JAES 1997), publishes a plate-class reverb in
the style of the 1980s studio reverberators, at a 29761 Hz design rate; its lengths scale by `fs / 29761`. Structure:

1. **Pre-delay**, then a one-pole **bandwidth** low-pass (coefficient 0.9995).
2. **Input diffusers**: four all-passes in series, 142 and 107 samples at coefficient 0.75, 379 and 277 at 0.625.
3. **The tank**, two halves in a figure-of-eight, each half's end feeding the other's start:
   - left: a *modulated* all-pass of 672 samples (decay diffusion 1, coefficient -0.70, its length swept by up to 16
     samples at about 1 Hz), a delay of 4453, a one-pole **damping** low-pass (coefficient 0.0005), a gain of *decay*
     (0.5 default), an all-pass of 1800 (decay diffusion 2, coefficient `clamp(decay + 0.15, 0.25, 0.5)`), a delay of
     3720, a gain of decay;
   - right: the same with 908, 4217, 2656 and 3163.
4. **Output taps**, seven a side, scaled by 0.6. Left: +266 and +2974 from the right half's first delay, -1913 from
   its second all-pass, +1996 from its second delay, -1990 from the left half's first delay, -187 from its second
   all-pass, -1066 from its second delay. Right: the mirror image, +353 and +3627 from the left half's first delay,
   -1228 from its second all-pass, +2673 from its second delay, -2111 from the right half's first delay, -335 from its
   second all-pass, -121 from its second delay.

The modulated all-passes smear the tank's modes so that no metallic ring builds up, and give the faint chorus of the
style. `pichenettes/eurorack`, `clouds/dsp/fx/reverb.h` (MIT, read for this chapter) realizes the same Griesinger
topology at 32 kHz with its own lengths (input all-passes 113, 162, 241 and 399; tank all-passes 1653, 2038, 1913 and
1663; delays 3411 and 4782), a single diffusion coefficient (0.625), two slow LFOs (0.5 and 0.3 Hz) modulating the
first diffuser and one tank delay, and 16-bit storage. Dattorro's paper also discusses the center-tap feedback chorus
of 2.1. Cost: about 12 delay reads and writes, 8 all-passes, two one-poles, 14 output taps: about 60 operations a
sample for a stereo output, under 100 KB of memory at 48 kHz.

### 7.3 The 1980s studio-reverb "random hall"

The digital reverberators of the 1980s kept their tanks small (memory was dear) and hid it with **random modulation
of delay lengths**: each tank delay's read point wanders smoothly and independently, so the modes never settle and the
tail sounds larger and lusher, at the price of slight pitch movement. Freeverb3's "progenitor" algorithms
(GPL-2.0-or-later) reconstruct this family: nested all-pass tanks with randomized modulation, bass and treble
multipliers of the decay time, and a crossover so that the low end decays at its own rate. The modulation source is a
smoothed random value per delay, at 0.5 to 2 Hz with depth of a few samples to tens of samples.

### 7.4 Frequency-dependent decay

A one-pole damping filter gives highs a shorter decay than lows but not independently set. A first-order shelf in the
loop (or a two-band split with separate loop gains) lets "bass multiplier" and "treble multiplier" set the decay of
each band as a ratio of the mid decay, the control the studio reverbs offered.

### 7.5 Hazards

- Feedback gain at or above one in any loop (keep a ceiling, compute gains from T60 and the loop's length).
- Denormals in the tank as the tail dies (flush).
- Mono compatibility: left and right taps must not cancel when summed.
- A "freeze" mode (decay at one, input muted) must still be bounded by the loop's soft clip.

### 7.6 Density: how many echoes and how many modes

Two numbers decide whether a tail sounds like a room or like a machine.
For a real room of volume `V` (cubic meters) and speed of sound `c`:

```
echoes a second at time t:     Ne(t) = 4 pi c^3 t^2 / V
modes for each hertz at f:     Nf(f) = 4 pi V f^2 / c^3
```

A room of 500 cubic meters passes 2500 echoes a second only 50 ms after
the sound, and holds 150 modes in every hertz at 1 kHz: both far beyond
what the ear resolves, which is why real rooms sound smooth. A network of
delays has to reach "beyond what the ear resolves" with far less:

- **Mode density is the total delay.** A loop of delay `tau` seconds has
  modes `1 / tau` apart, and a lossless network of several lines has as
  many modes as the sum of its delays in samples: the modes for each hertz
  equal the total delay in seconds. Schroeder's requirement, as Smith
  gives it (*Physical Audio Signal Processing*, "Mode density
  requirement"), is a total delay of at least 0.15 of the decay time: 0.3
  s of delay for a two-second tail, 14,400 samples at 48 kHz. Below it,
  single modes ring on at the end of the tail and the reverb sounds
  metallic or pitched. Above it, more is better without limit: one second
  of total delay for a two-second tail is lush, and costs only memory.
- **Echo density is the lines over their mean length, then the mixing.**
  `N` lines of mean delay `m` seconds return `N / m` echoes a second on the
  first pass, and each pass through a mixing matrix multiplies the paths.
  Schroeder asked for 1000 a second; Griesinger's observation, which
  practice confirms on drums and clicks, is that 10,000 a second are
  needed before a transient stops sounding grainy. Sixteen lines with a
  mean of 60 ms give 270 a second at first and pass 10,000 on the third
  trip, 150 to 200 ms in: too slow for a snare. Hence the diffuser.
- **Input diffusion buys early density cheaply.** A series all-pass of
  delay `d` turns one impulse into a train spaced `d` apart; four in
  series with unrelated lengths (the plate's 142, 107, 379 and 277 at its
  design rate) make hundreds of echoes in the first 20 ms before the tank
  has gone round once. An all-pass inside each line of the network does
  the same on every trip.
- **Lengths.** Mutually prime, so that no two lines' echoes coincide for a
  long time; spread over a ratio of 1.5 to 3 between the shortest and the
  longest, spaced geometrically with a little irregularity and then moved
  to the nearest prime; none a near multiple of another. The mean length
  follows the room: a real room's mean time between reflections is `4 V /
  (c S)` for surface `S`, 7 to 10 ms in a small room and 30 to 50 in a
  hall, and a
  Size control scales all lengths by one factor, re-rounded to primes at
  each setting, or scaled continuously with interpolated reads where Size
  must move while sounding.
- Faust's `de.prime_power_delays` (delays.lib, LGPL) makes line `i` a
  power of the `i`-th prime nearest a geometric target, so the lengths
  stay mutually prime at any Size without searching for primes; rounding
  to the nearest primes, as above, works as well.

### 7.7 Designing a feedback delay network

- **Start lossless.** With every loop gain at one and an orthogonal
  matrix, the network must hold its energy forever: an impulse in, the sum
  of squares of all the lines' contents constant to rounding. This one
  test, run when the network is built, proves the matrix and the
  bookkeeping; every later choice is then a loss added on purpose.
- **The matrix.**

  | Matrix | Operations for N lines | Mixing | Use |
  | --- | --- | --- | --- |
  | Householder, `I - (2/N) 1 1^T` | `2N` additions, one multiplication | each output keeps `1 - 2/N` of its own line | 4 lines; weak for 16, where it is nearly the identity |
  | Hadamard, by the fast transform | `N log2 N` additions, `N` scalings | every line into every line equally | 8, 16 or 32 lines: the fastest growth of density |
  | Householder in blocks of 4, the blocks then mixed by another | about `4N` additions | nearly as good as Hadamard | 16 lines where a power of two is not wanted |
  | Random orthogonal | `N^2` | good | never worth its cost |

- **Decay.** A line of delay `tau_i` seconds takes the gain `g_i = 10^(-3
  tau_i / T60)`, so every line loses the same decibels a second and the
  whole network decays at `T60` however the matrix mixes it.
- **Decay that depends on frequency, exactly at two points.** A one-pole
  low-pass in each line, `H_i(z) = g_i (1 - p_i) / (1 - p_i z^-1)`, has
  gain `g_i` at DC and `g_i (1 - p_i) / (1 + p_i)` at Nyquist. For a decay
  time at Nyquist of `a` times that at DC, the gain there must be `g_i^(1
  / a)`, so with `r_i = g_i^(1/a - 1)`,

  ```
  p_i = (1 - r_i) / (1 + r_i)
  ```

  worked out per line: longer lines need more damping than short ones,
  and giving every line the same pole, the common shortcut, makes the tail
  change color as it decays.
- **Three bands, the studio control.** A first-order low shelf and high
  shelf in each line, each line's shelf gains set from that line's delay
  and the band's own decay time by the formula above, give Bass and
  Treble multipliers of the decay time with crossover frequencies of the
  player's choosing. For exact decay times in octave bands, a small
  graphic equalizer in each line designed against the delay (Schlecht and
  Habets, "Accurate reverberation time control in feedback delay
  networks", DAFx 2017).
- **Correct the tone the decay has changed.** A band that decays for
  longer builds up more energy from a steady input, in proportion to its
  decay time. Jot's remedy is a tone filter outside the loop whose gain is
  proportional to `1 / sqrt(T60(f))`, which makes the reverb's steady
  level flat while its decay still differs by band. Without it, turning up
  the bass decay also turns up the bass.
- **Modulation.** Reading a line at a moving point smears its modes, which
  hides the remaining ringing of a small network, and costs pitch: a sweep
  of `D` samples at `fm` hertz detunes by up to `2 pi fm D / fs`, so 8
  samples at 1 Hz and 48 kHz is 1.8 cents, the edge of audibility on
  sustained piano and far below it on anything else. Rules: modulate a
  quarter to a half of the lines, each at its own rate between 0.1 and 2
  Hz and with its own smoothed random source (7.3); never by linear
  interpolation, whose loss inside a loop shortens the high decay by an
  amount that moves with the fraction; by an all-pass interpolator, which
  loses nothing, where the sweep is slow, or by cubic interpolation with
  the damping reduced to make up its loss.
- **Early reflections** are a separate, feed-forward structure: a tapped
  delay with 6 to 20 taps from a room's geometry, or a short sequence of
  velvet noise, sparse impulses of plus or minus one at 1500 to 2000 a
  second placed at random, which sounds as smooth as white noise and
  convolves with nothing but additions (Karjalainen and Järveläinen,
  "Reverberation modeling using velvet noise", AES 30th Conference, 2007;
  Välimäki, Holm-Rasmussen, Alary and Lehtonen, "Late reverberation
  synthesis using filtered velvet noise", Applied Sciences, 2017). Fifty
  milliseconds of it is about 100 additions a sample.

What each size costs, stereo output, with a shelf pair in each line and a
four-stage input diffuser:

| Network | Total delay for a 2 s tail | Operations a sample | Memory at 48 kHz | Character |
| --- | --- | --- | --- | --- |
| 4 lines, Householder | 0.3 s | about 60 | 60 KB | a small room; flutters on drums without modulation |
| 8 lines, Hadamard | 0.5 s | about 130 | 100 KB | good on pads and keys |
| 16 lines, Hadamard, all-pass in each | 1 s | about 300 | 200 KB | smooth on everything |
| 32 lines, Hadamard | 2 s | about 650 | 400 KB | dense from the first instant; halls |

A reverb is paid once for an instrument or a bus, not once a voice. At
about a third of a nanosecond an operation, the largest row is near 1% of
a core at 48 kHz: affordable on every bus that wants it.

### 7.8 A reverb of few bits

A small machine of 16-bit words, at 20 kHz, has a sound that floating point does not. What gives it:

- **The band.** Input and output each pass a seven-pole elliptic low pass, flat to 8 kHz, with nulls at 10.24, 11.815 and
  19.12 kHz. Its poles, in hertz: `-3954`, `-2948 ± 4799j`, `-1385 ± 7332j`, `-371 ± 8215j`. Matched to the z-plane
  (`z = e^(s/fs)`, gain set to 1 at 0 Hz) each pole and null stays at its own frequency; at 48 kHz it is within 1.2 dB at
  7 kHz.
- **Emphasis.** A shelf with its zero at 2 kHz and its pole at 6.3 kHz lifts the highs before the converter, and its exact
  inverse lowers them, and the converter's hiss, afterward.
- **The converter.** Twelve bits with a gain of 1, 2, 4 or 8 chosen for each sample, so its error follows the sound's level.
- **Coefficients of n/32.** A decay's gain `g = 10^(-3 L / (fs T))` for a round trip of `L` samples is far from most `n/32`.
  Two gains, one in each half of the loop, give products of `n m / 1024`, and the nearest pair is chosen. The longest time is
  at `31/32`, so a loop of 6,450 samples or more is needed for 70 s.
- **Truncation toward zero** at each store makes a tail end in silence, and not in a limit cycle. It also takes a little from
  quiet tails: a decay set to 2 s measures 1.7 to 2.0 s on noise.
- **Modes.** A slow triangle moves the end of each half's first all-pass by up to 8 samples in steps of 1/32; with two
  periods that do not divide each other (0.87 s and 1.15 s), no mode holds still.

The cost of both sides, measured: 135 ns a sample, the filters and the resampling included.

### 7.9 The reverbs' level

A reverb set to sound as loud as its input on steady noise sounds far
louder on short notes, because its tail goes on after each note ends: the
wet energy of plucked notes (a 220 Hz tone dying over 150 ms, twice a
second) measured from +0.4 to +10.4 dB over the notes across Reverb 1's
programs at their defaults, and -6.8 to -0.6 dB across Reverb 2's. With
Mix blending in a straight line, a Mix of 15% then already gave a
well-mixed tail on Reverb 1, and the programs differed by 11 dB.

Each program now carries its own `heard_decibels`, measured, not worked
out, so that every program of both reverbs at its defaults plays those
notes 8 dB under the notes themselves; a test holds each within 2 dB. At
that level a Mix of about 40% gives the tail that 15% gave Reverb 1
before, and changing programs no longer jumps in loudness. A longer decay
still makes a louder tail, as a real room does. The Chorus program of
Reverb 1 is left at its own level.

## 8. Spring Reverb

### 8.1 What it is

A spring tank: a transducer twists one end of one to three helical springs, a pickup at the other end reads them. The
spring is strongly dispersive: in the band below a transition frequency of a few kilohertz, group delay rises with
frequency, so each echo of a click arrives as a chirp, and repeated round trips give the dripping, "boing" sound of
surf guitar and dub. Kicking the tank makes a crash.

### 8.2 The model

Välimäki, Parker and Abel ("Parametric spring reverberation effect", JAES 2010) and Parker ("Efficient dispersion
generation structures for spring reverb emulation", EURASIP Journal on Advances in Signal Processing, 2011) build the
dispersion from **stretched all-passes**: first-order all-passes with each unit delay replaced by `z^-K`,
`H(z) = (a + z^-K)/(1 + a z^-K)`, cascaded tens to a hundred times. The cascade's group delay rises across each of its
K bands, giving the chirp; a feedback delay supplies the round trips; a low-pass at 4 to 5 kHz the transducers' limit;
a modulated delay length slight irregularity. The high-frequency part of the response is a separate, weaker chirp
path.

### 8.3 The open implementation read for this chapter

Surge XT's spring reverb by Jatin Chowdhury (`surge-synthesizer/surge`, `src/common/dsp/effects/chowdsp/
spring_reverb/`, GPL-3.0-or-later):

- Input mixed with the delayed feedback, `input - g * delayed`, through a fast tanh, then a 40 Hz DC blocker.
- One feedback delay of `1000 + 0.099 size fs` samples; feedback gain `0.001^(delay / (T60 fs))`, so it decays 60 dB in
  T60, with `T60 = 0.5 s * 9^(0.95 decay - 0.7 (1 - size²))` (about 0.5 to 4.5 s).
- A cascade of all-passes in four-lane vectors, gains alternating `g, -g, g, -g` with `g = 0.5 - 0.4 spin`, each of
  `0.35 ms + 3 ms size`: the dispersion, its strength set by "spin".
- A reflection network skewed by `0.95 reflections²`.
- A state-variable damping low-pass from 18 kHz down to 4 kHz.
- **Shake**: a half-cycle sine burst of 0.5 to 1 ms (longer with size), amplitude 2, written into the input: the tank
  being knocked.
- **Chaos**: each parameter update picks a random delay offset up to 7 % of the delay, smoothed over 50 ms and scaled
  by chaos cubed.

Cost: a dozen to a few dozen all-passes (each 2 to 3 operations, vectorisable four at a time), one delay, a tanh, a
low-pass: about 60 to 120 operations a sample a channel. A stereo spring is two decorrelated instances.

## 9. Tape Echo

A tape loop passing a record head, then one to four playback heads, then an erase head; the echo time is the head
spacing over the tape speed, so changing the speed changes every head's time together and the echoes glide in pitch,
the dub gesture. Each pass through the loop adds tape saturation, head-bump, high-frequency loss and wow and flutter.
The read is a delay line whose read distance is the head spacing divided by a smoothed speed; the speed's smoothing
(tens to hundreds of milliseconds, the motor's inertia) sets the glide. Feedback runs through the tape model and a
tone filter. The saturation, loss filters and wow and flutter are in `TAPE.md`; the multi-head tap structure is a multi-tap
delay (`DELAYS.md`).

## 10. Telephone, Radio and Small-Speaker Color

- **Band limit.** A narrowband telephone channel passes about 300 to 3400 Hz; a fourth-order band-pass (two high-pass
  and two low-pass sections) gives the steep edges that make the effect read instantly.
- **Small transducers.** A peak of 4 to 8 dB around 1 to 2 kHz (the earpiece's resonance), and a soft, asymmetric clip
  (the carbon microphone's nonlinearity) driven by level.
- **Codec.** Downsampling to 8 kHz with a hold, and 8-bit mu-law or A-law companding (the ITU G.711 curves:
  `y = sign(x) ln(1 + μ|x|)/ln(1 + μ)` with μ = 255), so quantization noise follows the level.
- **Line.** Hum at 50 or 60 Hz and its harmonics, faint noise, occasional dropouts.
- **Radio variants.** AM radio: a band-pass of 100 Hz to 5 kHz, light compression; walkie-talkie: 300 Hz to 3 kHz,
  heavy clipping, a squelch noise burst at note end.
- **Cost:** a few biquads and a curve: 20 to 40 operations a sample.

## 11. Stutter and Beat Repeat

A captured slice of the recent sound replayed in rhythm: the glitch fills of electronic music.

- **Capture.** A circular buffer always records (a few seconds, allocated at build time). On a trigger quantized to
  the song's grid, a slice of a chosen length (1/4 to 1/64 of a beat, or triplet) is marked.
- **Repeat.** The slice is replayed from its start for the stutter's duration; each repeat gets a short fade-in and
  fade-out (1 to 5 ms raised cosine) so the joins do not click; the slice length may shrink each repeat (a roll that
  accelerates) or its pitch fall (each repeat read slower), or a gate may cut each repeat short.
- **Reverse and pitch.** Reading backward or at another speed needs fractional reads (cubic).
- **Determinism.** Triggers placed by the song's clock, not by wall time, so exports match playback.
- **Cost:** one or two reads a sample with a window: under 20 operations.

## 12. Equalisers

- **Biquad sections.** The peaking, shelving, low-pass and high-pass designs of Robert Bristow-Johnson's freely
  published "Audio EQ Cookbook" are the common reference. Cost: five multiply-adds a band a channel. Near Nyquist the
  bilinear transform cramps the response (a high bell at 12 kHz narrows and its gain is wrong); Martin Vicanek's
  "Matched second order digital filters" (2016) matches the analog magnitude across the band, including at Nyquist, at
  the same running cost (only the coefficient formulas change).
- **Modulated EQ.** A biquad's direct form misbehaves when its coefficients move quickly; the trapezoidal SVF (Simper
  2013; `QUALITY_RESEARCH.md`, section 3.2) produces bells and shelves as mixes of its outputs and stays smooth under
  modulation, so an EQ whose frequencies move from a modulator uses it.
- **Crossovers.** Linkwitz-Riley fourth-order splits (two cascaded Butterworth second-order sections) sum to an
  all-pass, flat in magnitude, which a multiband effect needs. `sst-filters/LinkwitzRiley.h` (GPL-3.0-or-later).
- **Tilt.** A single control that raises one end and lowers the other around a pivot (first-order shelves, opposite
  gains): a broad tone control.
- **Open:** `sst-effects`, `include/sst/voice-effects/eq/` (GPL-3.0-or-later): a parametric N-band, a six-band
  graphic, a morphing EQ and a tilt EQ.

### 12.1 Matched designs, with their formulas

The bilinear transform squeezes the whole analog frequency axis under
Nyquist, so a bell or a low-pass near the top of the band comes out too
narrow and wrong in level. Vicanek's method keeps the analog poles by
their impulse response and then chooses the zeros so that the magnitude
matches the analog filter's at DC, at Nyquist and at the center. With `w0
= 2 pi f0 / fs` and an analog filter of quality `Q`:

```
poles, for q = 1 / (2Q):
    a1 = -2 e^(-q w0) cos( sqrt(1 - q^2) w0 )        if q <= 1
       = -2 e^(-q w0) cosh( sqrt(q^2 - 1) w0 )       otherwise
    a2 = e^(-2 q w0)

    p0 = 1 - sin^2(w0 / 2),   p1 = sin^2(w0 / 2),   p2 = 4 p0 p1
    A0 = (1 + a1 + a2)^2,     A1 = (1 - a1 + a2)^2, A2 = -4 a2

low-pass:
    R1 = (A0 p0 + A1 p1 + A2 p2) Q^2
    B0 = A0,   B1 = (R1 - B0 p0) / p1
    b0 = ( sqrt(B0) + sqrt(B1) ) / 2,   b1 = sqrt(B0) - b0,   b2 = 0

bell of linear gain G, the analog filter being
    (s^2 + s sqrt(G) / Q + 1) / (s^2 + s / (sqrt(G) Q) + 1),
    its poles from q = 1 / (2 Q sqrt(G)):
    R1 = (A0 p0 + A1 p1 + A2 p2) G^2
    R2 = (-A0 + A1 + 4 (p0 - p1) A2) G^2
    B0 = A0,   B2 = (R1 - R2 p1 - B0) / (4 p1^2),
    B1 = R2 + B0 + 4 (p1 - p0) B2
    W  = ( sqrt(B0) + sqrt(B1) ) / 2
    b0 = ( W + sqrt(W^2 + B2) ) / 2
    b1 = ( sqrt(B0) - sqrt(B1) ) / 2
    b2 = -B2 / (4 b0)
```

the filter being `(b0 + b1 z^-1 + b2 z^-2) / (1 + a1 z^-1 + a2 z^-2)`.
Checked for this chapter against the analog responses at 48 kHz:

| Filter | Error of the matched design at 10, 15 and 20 kHz | Error of the bilinear design |
| --- | --- | --- |
| Low-pass, 10 kHz, Q 2 | 0.0, 0.1, 0.9 dB | 0.0, -6.2, -17.2 dB |
| Low-pass, 16 kHz, Q 4 | 0.0, 0.0, 0.5 dB | -2.2, -2.0, -15.2 dB |
| Bell, 12 kHz, Q 2, +12 dB | 0.0, 0.1, 0.4 dB | -1.9, -3.0, -2.2 dB |
| Bell, 18 kHz, Q 3, +6 dB | 0.1, 0.1, 0.1 dB | -0.3, -2.1, -3.5 dB |
| Bell, 16 kHz, Q 1, -9 dB | -0.3, 0.0, -0.7 dB | 2.4, 0.6, 4.9 dB |

The square roots and exponentials are paid when a setting changes, not
each sample. The result is a direct-form filter, which must not have its
coefficients stepped quickly: a matched band that a modulator moves is
recomputed at the control rate and its coefficients interpolated, or the
band is run as a trapezoidal state-variable filter at twice the rate,
where cramping is too small to hear. For a fixed tone-shaping stage (an
equalizer's bands set by hand, a transformer's top resonance, a loss
filter), the matched design at the base rate is exact enough and costs
five multiply-adds.

### 12.2 Bands that narrow as they are boosted

In a passive-style or "musical" equalizer the bandwidth is not a separate
control: a small boost is broad and a large one narrow, because the
circuit's resonator is loaded less as the boost rises. The law that
describes these circuits well is a `Q` proportional to the gain's size:

```
Q(g) = Q0 + (Qmax - Q0) abs(g_dB) / g_max_dB
```

with `Q0` from 0.4 to 0.7 at the first decibel and `Qmax` from 1.5 to 3 at
full boost. Its merit is in use: a 2 dB lift is a broad tilt that cannot
sound peaky, and a 12 dB lift picks out one region, so the one knob does
what a player means at each end of its travel. Cuts usually keep the low
`Q` throughout, or use the boost's law mirrored, which makes a deep cut a
notch; the two are different instruments. Shelves have the matching
behavior in their overshoot: a shelf of quality above 0.707 dips before
it rises, the "resonant shelf" that lets a bass boost and a tightening cut
just above it come from one control.

Stepped frequencies are a feature of such equalizers and an advantage in
a tracker: a band chosen from a dozen musically spaced centers is set by
ear in two steps, and its coefficients can be worked out ahead for every
choice.

### 12.3 An equalizer inside an amplifier

Where the bands sit between amplifier stages and a transformer (section
17), the order of events gives the color: a boost raises the level into
the stage that follows, so the boosted region saturates first and the
boost's top is rounded off, while a cut lowers it and cleans the stage
up. The chain is: input stage with its soft curve; the bands; the make-up
amplifier, which is where a boosted band meets a ceiling; the output
transformer, which saturates in the bass by flux and so answers a low
boost with thickness and third harmonic instead of level. Two settings
describe it: Drive, the level the whole chain works at, and Color, the
share of the stages' curves against a clean path. With both at their
lowest the stage is the plain equalizer.

Each nonlinear stage is anti-aliased as section 17 says. The bands
themselves are linear and need no oversampling, but they sit inside the
oversampled region, so they are designed for the running rate: at four
times the rate the bilinear forms are already within a few tenths of a
decibel at 20 kHz, and the matched design is unnecessary.

### 12.4 A bank of three resonators

Three band-passes in parallel, low, middle and high, each with a
frequency, a `Q` and a level, mixed with the dry sound: the fixed
"resonators" of the 1970s polyphonic ensembles, which turned a plain
divided-down wave into strings, voices or a hollow reed by standing three
formants on it. Design points:

- **Constant peak gain.** A band-pass whose peak stays at one as `Q`
  changes (the state-variable filter's band output times `1/Q`), so that
  `Q` narrows the band without making it louder; Level then means level.
- **Ranges that overlap.** Low about 60 to 300 Hz, middle 300 Hz to 1.5
  kHz, high 1.5 to 6 kHz, each sweepable an octave past its neighbors, `Q`
  from 0.7 to 12. Two bands may sit a third apart for a single wide peak
  with a dip, which is a vowel.
- **Phase between neighbors.** Two band-passes in parallel cancel between
  their centers when in phase, leaving a notch. Inverting the middle band
  fills the gaps, as a formant synthesizer's parallel branch does. Which
  is better depends on the sound, so the choice is a shown setting.
- **With the dry sound.** The bands are added to the dry signal, not
  substituted: at a mix of a third the result is the source with three
  bumps of up to 12 dB, the classic use; fully wet it is a formant filter.
- **Moved slowly**, the three centers swept together by one modulator give
  a phaser-like motion with no notches; swept apart, a vowel glide.

Cost: three state-variable filters, about 35 operations a sample, once
for the instrument since the bank follows the sum of its voices.

### 12.5 The passive program equalizer (the Program EQ)

The 1950s passive program equalizer is a network of resistors, two
capacitors' worth of low section, an inductor-capacitor tank and a shelf
capacitor, which only takes level away (about 24 dB), followed by an
amplifier that makes the level back up. Its curves come from the network,
and two of its knobs, the low boost and the low cut, act at one frequency
at once, which no pair of separate filters reproduces. llamatron models the
network itself as a wave digital filter, after EQP-WDF-1A by Alberto
Barrera (GPL-3.0), whose values were tuned against a circuit simulation.

**The network.** One loop from the input voltage to ground:

```
loop       = series(upper, low boost)
upper      = series(high boost, middle)
high boost = series(boost top, parallel(tank, boost bottom))
tank       = series(series(C_t, L_t), R_bw)
middle     = parallel(high cut, low cut and load)
high cut   = series(cut top, parallel(cut bottom, series(C_s, 91 ohm)))
low cut and load = series(parallel(C_1, R_lc), series(1k, 10k))
low boost  = parallel(R_lb, C_2)
output     = V(10k) - V(low boost)
```

- **Low boost:** R_lb, 0 to 8.2k, across C_2 in the ground return. At 0
  it shorts C_2. Turned up, C_2's rising impedance under the step lifts the
  voltage the output sees.
- **Low cut:** R_lc, 0 to 110k, across C_1 = C_2 / 30 in series with the
  load. At 0 it shorts C_1. Turned up, C_1 blocks the lows. C_1 being thirty
  times smaller puts the cut's corner above the boost's, so both together
  give a bump under the step and a dip above it.
- **High boost:** a 12k pot as a divider, its lower leg shunted by the
  tank. The tank's low impedance at resonance raises the loop's current
  there, a peak. The bandwidth knob is the tank's resistor, R_bw = 390 +
  3.9k turn: more resistance lowers the tank's Q and broadens the peak.
- **High cut:** a 1k pot as a divider beside the load, its lower leg
  shunted by C_s in series with 91 ohm: a first-order shelf that draws the
  highs away from the load.

**Values.**

| Part | Value |
| --- | --- |
| C_2 at 20, 30, 60, 100 Hz | 2.2, 1.1, 0.56, 0.33 uF |
| C_2 at the steps between, 45, 80, 150 Hz | 33 uF Hz / f: 0.74, 0.42, 0.22 uF |
| Tank | sqrt(L/C) = sqrt(12e6) = 3464 ohm; C = 1/(2 pi f 3464), L = 3464/(2 pi f) |
| C_s | 1.35e-3 F Hz / f: 270 nF at 5 kHz, 68 nF at 20 kHz |

**Discretization.** Voltage waves, a = v + R i and b = v - R i. A
capacitor's port resistance is T/(2C) and it sends back the wave it took
a sample ago; an inductor's is 2L/T and it sends that wave back reversed
(the bilinear rule). A series join of children R1 and R2 has R = R1 + R2,
sends up -(b1 + b2), and sends down b_k - (R_k / R)(b1 + b2 + a). A parallel
join has R = R1 R2 / (R1 + R2), sends up (G1 b1 + G2 b2) / (G1 + G2), and
sends down a + b_up - b_k. The ideal voltage source at the root sends down
2 V_in - b_up. With every port resistance positive the network stays passive
when its resistances move each sample, so a modulated knob cannot make it
run away.

**Prewarping.** The bilinear rule pulls a 16 kHz resonance down to about
12.4 kHz at 48 kHz. Rather than oversampling, the tank and the shelf
capacitor are tuned to the analog frequency f_a = (fs / pi) tan(pi f / fs),
the step held under 0.45 fs, which lands each where its step says; with L/C
kept, the tank's impedance and Q stay as designed.

**Tapers, measured.** The research suggested audio tapers, (10^(2x) - 1) /
99, on both boosts and the low cut, and a reverse audio taper on the high
cut. Measured through the network, the audio taper suits the low knobs
(halfway gives 5 dB of a 16 dB boost and 5.4 dB of a 20 dB cut), but leaves
the high boost silent until the last fifth of its turn (0.3 dB at halfway
of 13 dB), and the reverse taper spends a quarter of the high cut in the
first tenth. A square-root taper on both high knobs spreads them evenly:
halfway gives 6.3 dB of 13 and 7.2 dB of 16.

**Measured curves, at 48 kHz, knobs at full:**

| Setting | 20 Hz | 60 Hz | 200 Hz | 500 Hz | 1 kHz | 8 kHz | 16 kHz |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Low boost, 60 Hz | +15.8 | +13.3 | +6.2 | +1.9 | +0.6 | 0.0 | 0.0 |
| Low cut, 60 Hz | -19.9 | -18.1 | -11.6 | -5.3 | -2.1 | 0.0 | 0.0 |
| Both | +15.0 | +12.3 | +3.3 | -6.3 | -3.4 | 0.0 | 0.0 |
| High boost, 8 kHz, sharp | | | | | +0.7 | +20.0 | +4.4 |
| High boost, 8 kHz, broad | | | | | +1.0 | +10.0 | +5.0 |
| High cut, shelf at 5 kHz | | | -0.4 | -2.0 | -5.2 | -18.2 | -19.8 |

**Make-up and color.** The gain at rest is worked out from the resistors
with every pot's leg at its rest: the middle's 1k parallel with the 11k
load against the 12k upper leg, times the load's 10/11. The color is
tanh(0.35 x + 0.2) - tanh(0.2), divided by its slope at zero, so a quiet
sound passes at its own level and a loud one bends a little more on one
side, adding a little second harmonic. It runs at twice the rate behind the
halfband (section 17's anti-aliasing): averaging the curve by its
antiderivative instead acts as a half-sample average, cos(pi f / fs), which
took 6 dB off at 16 kHz and 11.7 dB at 20 kHz even at rest. A 3 Hz
high-pass takes out the offset its bend leaves; at 10 Hz it took 0.44 dB
off at 30 Hz.

**Gliding.** Each knob's turn and each frequency (in its logarithm) glides
to its target with a one-pole of 10 ms, and the joins are set again each
sample only while one is moving. A knob moved all the way at once bends a
low tone no more sharply than the tone does steady.

**Cost**, measured alone in one block of a one-voice instrument: about 50 ns
a sample at rest, 0.24% of a 128-frame block at 48 kHz, 0.39 of Reverb 1.

**Swept frequencies.** The Mod Matrix moves each of the three frequencies
as a place from 0 to 1 across its steps, evenly in pitch: hertz = lowest
(highest / lowest)^place. The low section's capacitor between two steps is
interpolated in the logs of both the hertz and the capacitance, since the
classic steps do not follow one law (2.2 uF at 20 Hz, then about 33 uF Hz
over the hertz). A swept high boost from 8 kHz to 9 kHz puts its peak at
9 kHz, louder there than at either step beside it.

**Two sides of a stereo unit.** A stereo program equalizer is two mono
networks built from parts that each sit somewhere within their tolerance, so
its two channels never measure quite alike. On a stereo sound, each side's
network takes its own parts: every pot, capacitor and inductor is spread 2%
(the left half of that above the page's value and the right half below),
and the make-up stage's gain 0.3 dB. Spreading a tank's capacitor and
inductor together moves its peak by the same 2%, and the shelf's corner and
the low section's corner move with their capacitors. With the high boost at
0.6, a 3 kHz tone comes out 0.43 dB apart between the sides, and their
average is within 0.003 dB of the page's. The spread is worked out when the
network is set, so it costs nothing a sample. A mono sound plays the page's
values exactly.

**Open sources read**, each under a license compatible with GPL-3.0:
EQP-WDF-1A (GPL-3.0), its circuit and values; Pult-EQ (GPL-3.0), whose
knob ranges are narrower; faust-wdf-library (MIT), whose passive equalizer
example has its 8 kHz step built as 6 kHz and its 16 kHz step resonating
at 9.4 kHz, so its frequency tables are not used; Faust's `wdmodels.lib`
and `filters.lib` (STK-4.3).

### 12.6 Filters that glide: the trapezoidal one-pole and state-variable filter

An equalizer whose frequency moves every sample (a glide after an edit, a
Mod Matrix route) is built from trapezoidal integrators, after Simper's
"Linear Trap Integrated SVF" (2013) and Zavalishin's "The Art of VA Filter
Design": a direct-form biquad can thump or blow up when its coefficients
step, while these keep their state as the integrators' and stay smooth.
With the integrator gain g = tan(pi f / fs), f held under 0.45 fs so the
corner lands exactly where asked:

```
one-pole:   share = g / (1 + g);  v = (x - s) share;  low = v + s;  s = low + v;  high = x - low

two-pole, damping k = 1/Q:
    a1 = 1 / (1 + g (g + k));  a2 = g a1;  a3 = g a2
    v3 = x - ic2
    band = a1 ic1 + a2 v3;     low = ic2 + a2 ic1 + a3 v3
    ic1 = 2 band - ic1;        ic2 = 2 low - ic2
    high = x - k band - low
```

At k = sqrt(2) (Q = 1/sqrt(2)) the low and high outputs are second-order
Butterworth filters, 3 dB down at the corner (held by a test to 0.05 dB).

### 12.7 The Cut Filter

Each side is a Butterworth filter: one section at Q 0.707 for 12 dB an
octave, or two at Q 0.5412 and 1.3066 for 24 dB. Both slopes run side by
side and a 10 ms glide blends between them, so a changed slope does not
click; whether the side is on glides the same way between the filtered and
the dry sound, and the frequency glides evenly in pitch across its steps.
Measured: 3.0 dB down at the step; an octave past it, 12.3 and 24.1 dB down;
a new one (20 Hz and 20 kHz, 24 and 12 dB) is within 0.2 dB from 50 Hz to
15 kHz at 48 kHz, the 20 kHz cut, prewarped, taking 0.11 dB at 15 kHz.
Cost: 18.5 ns a sample.

### 12.8 The Tilt EQ

One first-order split does it. With G the Tilt's gain and the split's
corner at the pivot w0 times G:

```
H(s) = G s / (s + w0 G) + (1 / G) w0 G / (s + w0 G) = (G s + w0) / (s + w0 G)
```

which is 1 / G at the bottom, G at the top and exactly 1 in size at the
pivot, so both ends move by the Tilt and the pivot not at all. The output is
G times the split's high part plus its low part over G. Measured: at +6 dB,
the pivot within 0.05 dB and 20 Hz and 20 kHz each within 1 dB of 6 dB.
Cost: 6.3 ns a sample.

### 12.9 The Shelf EQ

Each shelf runs two filters side by side, blended by its Slope with a
10 ms glide:

- **Gentle, 6 dB an octave:** the classic hi-fi tone control's shelf, a
  first-order shelf matched to the circuit's level at the bottom, the
  turnover and the top of the band (Vicanek's matched one-pole shelf), a
  cut moving its turnover by its own gain so that it mirrors a lift. It
  follows the circuit to within a third of a decibel at full lift or cut,
  up to 20 kHz.
- **Firm, 12 dB an octave:** a state-variable shelf at Q 0.707, so it has
  no bump. With A = 10^(dB / 40): a low shelf takes g / sqrt(A) and mixes
  x + k (A - 1) band + (A^2 - 1) low; a high shelf takes g sqrt(A) and mixes
  A^2 x + k (1 - A) A band + (1 - A^2) low.

At 0 dB both are exactly the input, the gentle's feedback zero and the
firm's mix 1, 0, 0. Its defaults, 100 Hz and 10 kHz at 6 dB, are the tone
control effect it replaced. Cost: 13.3 ns a sample, both filters of both
shelves always running so that a changed slope glides from a warm filter;
the gentle shelves alone cost 4.3 ns.

### 12.10 A matched second-order shelf

Faust's vaeffects.lib (the matched designs, MIT) adds to 12.1 Vicanek's fit of a Butterworth shelf (its
`_shelf2Matched`), matched to the analog shelf at DC, at Nyquist and at the corner as 12.1's bell is. The Shelf EQ's
firm slope is a state-variable shelf (12.9), exact at the corner but cramped near Nyquist by the bilinear rule; the
matched shelf is the alternative if the firm high shelf at 12 or 16 kHz is ever measured too far from the analog
curve. Faust's recurrence that keeps only small numbers multiplying its states matters in single precision only.

## 13. Filter as an Effect

Any voice filter (`QUALITY_RESEARCH.md`, section 3) placed after the voices, with its cutoff moved by an LFO, a
tempo-synced envelope, or an envelope follower of the input (auto-wah: a follower with fast attack, 50 to 200 ms
release, moving a resonant band-pass or low-pass over two to three octaves). One shared filter on the summed signal
costs one filter, not one per voice, but sweeps all notes together.

## 14. The Spectral Band Filter

### 14.1 What it is

A bank of band-pass filters splits the sound into bands, each band's level set and moved independently, then sums
them: a graphic EQ whose sliders move, a fixed-filter bank of the kind 1970s studios used for formant shifting, and the
analysis half of a vocoder. Moving the band levels in patterns (a tilt sweeping, odd bands against even, a spectral
"comb" walking up) gives motion without pitch change.

### 14.2 Designs

- **Parallel band-passes.** Each band a second-order (or cascaded fourth-order) band-pass at its center, constant Q.
  The sum is not flat: there are ripples between bands, and the phase of neighboring bands differs, so with all
  levels at unity the sound is colored. Acceptable as an effect; Q of about 2 to 4 for third-octave bands, 1.4 for
  octave bands.
- **Crossover trees.** Successive Linkwitz-Riley splits give bands whose sum is an all-pass: unity levels reproduce the
  input exactly in magnitude, so the effect is transparent at rest. Each split costs two second-order sections a path;
  N bands need N - 1 splits plus all-pass phase compensation of the earlier bands so that every band arrives with the
  same phase.
- **Multirate banks.** Low bands are filtered at a decimated rate (half, a quarter), since a band-pass at 100 Hz does
  not need 48 kHz; this saves most of the cost of many bands. `pichenettes/eurorack`, `warps/dsp/filter_bank.cc` (MIT,
  read for this chapter): 20 bands, groups of bands at decimation factors with their own sample-rate converters, each
  band a cascade of state-variable passes, and per-band delay lines compensating group delay so the bands sum aligned.
- **Short-time Fourier transform.** Exact and flexible (any number of bands), but adds a frame of latency (10 to 40 ms)
  and costs an FFT a hop; a filter bank suits a synthesizer's chain better.
- **Open:** Surge XT's vocoder (GPL-3.0-or-later) runs up to 20 biquad bands in SIMD; the Faust standard library's
  filter banks (Julius O. Smith's `mth_octave_filterbank` among them; license per function, mostly MIT-style).

### 14.3 Band levels and smoothing

Each band's gain needs a smoother (5 to 20 ms) to avoid zipper noise as it moves; gains in decibels interpolated in
the log domain sound even. Pattern generators over the bands (a moving peak, a tilt, a random walk per band) are
control-rate work.

### 14.4 Cost

Twelve parallel second-order bands: about 60 operations a sample; with multirate decimation of the lower half, about
40. A crossover tree of 8 bands with phase compensation: about 100.

## 15. Variance: a Wandering Short Delay and a Recovering Low-Pass Gate

### 15.1 What it is

A subtle, lo-fi undercurrent: the sound passed through a short delay whose time wanders at random, so its pitch drifts
irregularly by a few cents, then through a low-pass gate whose opening follows the sound's own envelope, so that the
softened, slightly blurred tone brightens again on each attack. It belongs with worn tape and old samplers, but its
wander is random rather than periodic.

### 15.2 The wander

- **Delay range.** A base of 5 to 20 ms keeps the delay from reading as an echo; depth of 0.1 to 2 ms keeps it subtle.
  By the formula of section 1, a wander of 1 ms changing over about 0.3 s moves pitch by roughly 0.3 % (5 cents).
- **The random source.** New random targets arrive at random times, as a Poisson process whose mean rate is the "Rate"
  (0.1 to 10 a second: rare to nervous), each a value drawn uniformly or from a normal distribution within the depth.
  The delay approaches each target through a smoother whose time is the "Damp": a critically damped two-pole (two
  one-poles in series) makes each wander an S-curve with no overshoot; a very long damp turns the wander into a slow
  drift no longer heard as pitch. Pitch deviation is the derivative of the delay, so a two-pole smoother keeps pitch
  itself continuous, where a one-pole would jump pitch at each new target.
- **Alternatives.** Smoothed noise (white noise through a two-pole low-pass), or a sum of two or three slow sines at
  unrelated rates (cheaper, but periodic over long times); the Poisson-target form gives the most musical "event"
  character.

### 15.3 The recovery low-pass gate

An envelope follower of the dry input (fast attack, 1 to 5 ms; release 50 to 300 ms) drives the cutoff of a one- or
two-pole low-pass from a dark floor (800 Hz to 2 kHz) up to fully open, scaled by "LPG"; through the vactrol model
(`QUALITY_RESEARCH.md`, section 8) the opening has the cell's fast-on, slow-off shape and its level-dependence. Loud
attacks come through bright; tails and quiet notes are soft and slightly smeared.

### 15.4 Cost

One delay read with cubic interpolation, a two-pole smoother at control rate, an envelope follower, a one- or two-pole
filter with coefficients from a table: about 30 operations a sample.

## 16. Compressors, and the Variable-Gain Tube Compressor

### 16.1 The parts of any compressor

Giannoulis, Massberg and Reiss ("Digital dynamic range compressor design:
a tutorial and analysis", JAES 2012) set out the choices and measure them.
A compressor is a level detector, a gain computer and a gain element:

```
level, in decibels:      x = 20 log10( abs(input) )
gain computer, threshold T, ratio R, knee width W:
    y = x                                        if 2 (x - T) < -W
    y = x + (1/R - 1) (x - T + W/2)^2 / (2 W)    if abs(2 (x - T)) <= W
    y = T + (x - T) / R                          otherwise
wanted reduction:        c = x - y               (zero or more)
smoothed, attack and release coefficients aA and aR:
    s = aA s + (1 - aA) c      if c > s
      = aR s + (1 - aR) c      otherwise
gain = 10^(-s / 20)
```

with a coefficient `a = e^(-1 / (time fs))`. The paper's findings that
matter to the sound:

- **Smooth the reduction in decibels, after the gain computer.** Smoothing
  the level before the computer makes the knee move with the attack and
  the release hang; smoothing in decibels after it gives a release that
  falls at a steady number of decibels a second, which is what the ear
  takes as natural.
- **Peak or mean square.** A peak detector catches transients; a mean
  square one (the square averaged over 5 to 50 ms, then the logarithm)
  follows loudness and lets transients through. They are different
  instruments.
- **Forward or backward.** A feed-forward design measures the input and
  can have any ratio. A feedback design measures its own output: its
  effective ratio is limited, its knee is soft by nature, and its attack
  slows as it approaches its target, since the error it sees shrinks as it
  acts. The classic tube and optical compressors are feedback designs and
  owe their ease to it. In a sampled model the feedback uses the output
  of the sample before; at 48 kHz that is 21 microseconds, short beside
  any attack time, and it is not worth solving the loop exactly.
- **The gain signal is audio.** A gain that moves in a fifth of a
  millisecond has content up to several kilohertz; multiplied by the
  sound it makes sum and difference tones, which above Nyquist fold back.
  With attacks under a millisecond the detector and the multiplication
  run at twice the rate, or the gain passes a one-pole at 2 to 4 kHz,
  which rounds the fastest attacks slightly.
- **Linking.** For a stereo pair the larger of the two reductions drives
  both channels, so the image does not move toward the quieter side;
  unlinked, each side has its own. In the mid and side form the pair is
  turned into `M = (L + R) / 2` and `S = (L - R) / 2`, each compressed
  with its own detector and turned back, which tightens the center and
  leaves the width, or the reverse.

### 16.2 The variable-gain tube cell

In a variable-gain tube compressor the gain element is a pair of
remote-cutoff tubes in push-pull whose grids are biased by the rectified
output. A remote-cutoff tube is made so that its current falls smoothly,
nearly exponentially, with grid voltage over a wide range. Taking the
exponential law for each tube, `i = I0 e^(v / Vc)`, the pair driven in
antiphase by the signal `x` on top of a bias `b`:

```
i1 - i2 = I0 e^(b / Vc) ( e^(x / Vc) - e^(-x / Vc) ) = 2 I0 e^(b / Vc) sinh( x / Vc )
```

Everything that characterizes the type is in this one line:

- **The gain is exponential in the bias**: `e^(b / Vc)`, so a control
  voltage linear in the sidechain gives a reduction linear in decibels.
  The control law needs no shaping.
- **The curve is a hyperbolic sine**, an expanding odd curve: its third
  harmonic is `(X / Vc)^2 / 24` of the fundamental for a signal of peak
  `X`, 0.5% at a peak of a third of `Vc`, and it has no ceiling of its
  own.
- **Distortion grows with compression**, not because the cell changes
  shape but because in a feedback compressor a deeper reduction means a
  hotter input: `X` rises while the output holds. Ten decibels more
  reduction is ten decibels more signal at the grids and twenty more of
  third harmonic. The Color setting is the ratio of the working level to
  `Vc`: clean with a large `Vc`, dirty with a small one, the gain made up
  after.
- **Even harmonics from imbalance.** Two tubes never match; a mismatch of
  a few percent in `I0` leaves a little second harmonic, and lets some of
  the bias voltage through as a thump on fast attacks. Both are drawn for
  the unit from its seed, and the thump is worth a ceiling.
- **The transformer after it** (section 17.3) rounds the low end and
  catches what the cell lets through.

The antiderivative of `sinh` is `cosh`, so first-order ADAA is exact and
cheap (`QUALITY_RESEARCH.md`, section 5); `e^(x/Vc)` and `e^(-x/Vc)` are
one exponential and its reciprocal.

### 16.3 A release that follows the program

The sidechain's memory is two capacitors, not one: a small one that
discharges quickly in series with a large one that discharges slowly,
both charged by the same rectified current. With `d` the rectified,
amplified output and `Ra` the charging resistance:

```
charging current:   i = max(0, d - v1 - v2) / Ra
fast branch:        dv1/dt = ( i - v1 / R1 ) / C1          R1 C1 = 0.1 to 0.8 s
slow branch:        dv2/dt = ( i - v2 / R2 ) / C2          R2 C2 = 2 to 10 s,  C2 = 5 to 20 C1
control voltage:    b = -(v1 + v2)
```

A single peak puts the same charge on both capacitors, which is a large
voltage on the small one and a small one on the large: the reduction is
nearly all in the fast branch and lets go in a fraction of a second, so a
drum hit does not leave a hole. A sustained loud passage keeps charging,
and the large capacitor fills: when the passage ends, the fast part lets
go at once and the rest holds for seconds, so the level does not pump up
between phrases. No detector of the program's kind is involved; the two
time constants do it, and the behavior is continuous between the
extremes. The fixed settings of such a unit are single pairs of attack
and release; the program-following ones are this network.

The attack is `Ra` against the capacitors, 0.2 to 0.8 ms on the fast
settings: fast enough to act within a cycle of a bass note, which is why
the fastest settings distort low notes (the gain rides the waveform). A
model keeps this, as the hardware's sound, and it is one more reason for
the doubled rate.

Per sample: one exponential, its reciprocal, two one-poles with a shared
current, the rectifier and the multiply; about 40 operations a channel,
80 at twice the rate, with the filters. Its transformer stage is 17.3's.

### 16.4 Hazards

- A detector fed by a signal with DC never releases; the sidechain is
  high-passed at 20 to 40 Hz.
- Make-up gain after deep reduction multiplies whatever passes during the
  attack; the stage's output still meets the instrument's ceiling (SY14).
- A linked detector must take both channels in the same sample, or the
  image jitters.
- Reduction in decibels smoothed by a one-pole reaches tiny values and
  stays there: a denormal trap, flushed like any other.

## 17. Character Stages: Tubes, Iron and Class A

A character stage is a short circuit that a sound passes through for its
color: a tube, a transformer, a discrete amplifier. Each is worth doing
from its physics, because what makes one pleasant is not its static curve
but how the curve moves with the signal: a bias that shifts as it gets
loud, a core that saturates more in the bass. A fixed waveshaper, however
well anti-aliased, has none of that.

### 17.1 The triode

Koren ("Improved vacuum tube models for SPICE simulations", Glass Audio,
1996) gives the plate current of a triode from its grid and plate
voltages, both measured from the cathode:

```
E1 = (Vp / kP) ln( 1 + exp( kP ( 1/mu + Vg / sqrt(kVB + Vp^2) ) ) )
Ip = 2 E1^X / kG1       for E1 > 0, else 0
```

| Triode | mu | X | kG1 | kP | kVB | Grid resistance when conducting |
| --- | --- | --- | --- | --- | --- | --- |
| High-gain small-signal twin triode | 100 | 1.4 | 1060 | 600 | 300 | 2 kilohms |
| Medium-gain small-signal twin triode | 21.5 | 1.3 | 1180 | 84 | 300 | 2 kilohms |
| Low-noise frame-grid twin triode | 28 | 1.3 | 330 | 320 | 300 | 2 kilohms |

(his fits for three common types; currents in amperes, voltages in
volts.) The grid draws no current while it is negative and conducts
through about 2 kilohms once it rises above the cathode. Dempwolf and
Zölzer ("A physically-motivated triode model for circuit simulations",
DAFx 2011) refine the grid current and the region near cutoff from
measurements; Cohen and Hélie ("Measures and parameter estimation of
triodes for the real-time simulation of a multi-stage guitar
preamplifier", AES Convention 129, 2010) fit such models to measured
tubes.

### 17.2 One stage, and why it leans

The common-cathode stage: the signal reaches the grid through a coupling
capacitor `Cc` with a grid leak `Rg` to ground; the cathode sits on a
resistor `Rk` bypassed by a capacitor `Ck`; the plate hangs from the
supply `B` on a load `Rp`, and the output is taken from the plate through
another capacitor. Its equations, three states and one implicit unknown:

```
grid:      Cc d(x - Vg)/dt = Vg / Rg + Ig(Vg - Vk)
cathode:   Ck dVk/dt       = Ip + Ig - Vk / Rk
plate:     Vp = B - Rp Ip( Vg - Vk, Vp - Vk )         # implicit in Ip
output:    a high-pass of Vp
Ig(v) = max(0, v) / Rgi, its corner rounded
```

Each sample, with the capacitors' voltages held by the trapezoidal rule,
the plate equation is one equation in `Ip`: monotonic, so Newton's method
from the last sample's value meets in two passes (`QUALITY_RESEARCH.md`,
section 3.8), or the solved plate voltage is tabulated against the
grid-to-cathode voltage and the cathode voltage in two dimensions. What
the stage does, each from the equations:

- **It is asymmetric.** Toward cutoff (grid negative) the current fades
  gradually, as a power of 1.3 to 1.4; toward the positive side the plate
  bottoms and the grid begins to conduct, which clips the input itself
  against the source's impedance. One side is round, the other flat: the
  second harmonic leads, at a few percent well before clipping.
- **The bias moves with level.** Three mechanisms, three times. Grid
  current on peaks charges `Cc`, pulling the grid's resting point
  negative: after a loud passage the stage sits nearer cutoff and
  recovers over `Rg Cc`, 10 to 100 ms. A larger mean current raises the
  cathode's voltage on `Ck`, with `Rk Ck`, 5 to 50 ms, also toward
  cutoff. And the supply sags under load over 50 to 200 ms where it is
  modeled. All three make a loud signal more one-sided and a little
  quieter, and all three recover audibly: the stage "leans" into loud
  passages and breathes out after. This is the warmth of a single-ended
  stage, and it is absent from any memoryless curve.
- **An unbypassed cathode is feedback.** Without `Ck` the cathode follows
  the signal and the stage has less gain and less distortion: the bypass
  capacitor's size sets a frequency below which the stage is cleaner and
  quieter, a tone control that is also a distortion control.

**Push-pull.** Two such devices driven in antiphase and their outputs
subtracted, `f(b + x) - f(b - x)` for a single device's curve `f` at a
bias `b`. The even harmonics cancel and the odd add: a balanced cell at
rest is nearly clean, with a soft third harmonic that grows with level,
and it is symmetric, so it does not lean. Mismatch of a few percent
between the halves leaves a trace of second harmonic. Biased cold, so
that each side cuts off for part of the cycle, the hand-over near zero
makes crossover distortion, harsh at low level; a model keeps the bias
warm unless that is wanted.

Aliasing and cost. The stage has memory, so antiderivative methods do not
apply directly (`QUALITY_RESEARCH.md`, section 5.4); it runs at four
times the rate, where its smooth curve needs no more (section 4.1 there),
eight when driven into grid conduction, whose corner is the sharp
feature. The Koren current is a logarithm, an exponential, a square root
and a power, about 60 operations; two Newton passes at four times the
rate are about 600 operations a sample, a quarter of a microsecond, for
each stage. Tabulated in two dimensions with bilinear reads, a fifth of
that, at 100 to 200 KB for a table shared by every instance. A stage on
every track of a large song is then a few percent of a core.

**A cheaper exact form.** The grid is solved in closed form and only the
tube's own current is tabulated. With `v` the grid's voltage over the
cathode, `E` the source's open voltage over it and `k = Rs / (2 Rgi)`, a
rounded grid current `Ig = (v + sqrt(v^2 + c^2)) / (2 Rgi)` makes the
node's equation a quadratic whose root is

```
v = ( E (1 + k) - k sqrt( E^2 + (1 + 2k) c^2 ) ) / (1 + 2k)
```

which is `E` far below conduction and `E / (1 + 2k)` far above. The
current solved against its load is then a table of the grid's voltage (384
points, a cubic) and the supply's (12 rows, a line, since it moves slowly),
37 KB, shared. Only current past the corner may charge the capacitor, or a
resting stage drifts; and the resting grid's own conduction is taken from
it, so that a fixed positive bias is not leaked away.

- **Edges.** A pushed stage crosses its few working volts between two
  samples. Averaging the curve over the line between them, which is what
  first-order antiderivative anti-aliasing computes, lowered the stray tones
  of a 5 kHz note with 60 dB of drive from -34 to -61 dB at eight times the
  rate. Outside the working volts the curves are straight lines, so one
  point stands for each side and the rest are spent between.
- **The fold.** Past conduction the grid's current lifts the cathode and the
  plate with it, and never over the supply: a drop `D` across the load
  becomes `D^2 / (D + F)`, with `F` the grid current's lift. A stage starved
  until its plate rests at its bottom then rises both ways from rest and
  doubles the pitch.
- **Inverted dynamics.** Blocking alone cannot make a louder note quieter,
  since the wave's tops always reach conduction to keep the charge up. A
  screen that pulls the supply down with the grid's mean current does.
- **Loudness.** A make-up measured once, on three tones at an ordinary
  level, is wrong for every other level: a loud synth flattens against the
  tube and came out 8 to 11 dB quieter than it went in. The make-up now
  follows the sound's own loudness, weighed as the ear does, over 0.8 s,
  starting from the measured value. Sag's recovery and a breakaway
  stage's quieter loud notes are faster than that and are still heard; a
  long held note drifts back to its level.
- **Following the loudness without undoing it.** A gain taken as the
  square root of two exponentially averaged powers moves far faster than
  their time constant after a step up: the loud part soon dominates both
  averages, and the ratio settles within about a tenth of a second, which
  undoes any compression the stage makes. Hearing the powers over 0.2 s
  and then moving the gain itself, in decibels, over 1.2 s keeps a stage's
  own dynamics and makes up only the level it settles at.
- **Glue.** A class-A stage cannot compress loud passages by 2 to 4 dB
  while it adds only 3% of harmonics: the bias shifts that move with level
  change the wave's symmetry far more than its size, and measured here
  they made loud notes slightly louder. The compression of a tube chain
  comes from its shared supply sagging under the output stage's draw. The
  draw follows the output's magnitude, sagging in 5 ms and recovering in
  0.1 s, and the chain's gain is `1 / (1 + d draw)` between its stages,
  with `d` from the mean of how hard the stages are pushed (4.5 at the
  most). At the starting amounts a loud note after a quiet one is held 2.6
  dB down within its first 50 ms, 3.5 dB with both stages all the way up.
- **Breakup.** One stage sounds clean and then fizzy. Two in a row, the
  second fed through its own small coupling capacitor and high grid leak,
  round what the first clips and sputter as that capacitor fills. The
  grid's capacitance against the source (a one-pole at 11 to 25 kHz,
  before the tube, at the oversampled rate) and a gentle second-order
  roll-off at 6.5 kHz with a Q of 0.6 after the stages take the fizz away.
  How hard the first stage drives the second depends on the stage: a
  second stage driven hard covers a pentode's odd harmonics with its own
  even ones, and makes a breakaway stage dirty before it gives way.

Wave digital forms of the same stage keep each resistor and capacitor as
a parameter (Karjalainen and Pakarinen, "Wave digital simulation of a
vacuum-tube amplifier", ICASSP 2006; Pakarinen and Yeh, "A review of
digital techniques for modeling vacuum-tube guitar amplifiers", Computer
Music Journal, 2009, surveys every approach). Open code: `chowdsp_wdf`
(BSD-3-Clause) for the elements; Macak and Schimmel ("Real-time guitar
tube amplifier simulation using an approximation of differential
equations", DAFx 2010) for the tabulated solve.

### 17.3 The transformer

A transformer passes voltage by way of flux in an iron core, and the flux
is the integral of the voltage: `lambda = integral of v dt`. For a tone
of amplitude `V` at frequency `f` the flux swings by `V / (2 pi f)`: the
same level asks ten times the flux at 50 Hz as at 500 Hz. Iron saturates
at a certain flux, so a transformer saturates on volt-seconds, not on
volts: in the bass first, and on sustained low notes most. This is the
whole of "iron", and no curve applied to the signal itself can imitate
it, since the same curve would distort the treble equally.

The model. The primary is driven from a source of resistance `Rs`; the
core draws a magnetizing current `im` that depends on the flux; the load,
seen through the turns ratio, is `RL` across the core:

```
vm = ( v_in - Rs im(lambda) ) RL / (Rs + RL)     # the voltage across the core
d lambda / dt = vm
out = n vm
im(lambda) = (ls / L0) sinh( lambda / ls )       # without memory: saturating
```

`L0` is the inductance at small signals and `ls` the flux at which the
core begins to saturate. While `im` is small the core is an inductor and
the stage a first-order high-pass with corner `Rs RL / ((Rs + RL) 2 pi
L0)`, a few hertz to 20 Hz in a good transformer. As the flux approaches
`ls` the inductance falls, the corner climbs into the audible bass for
that part of each cycle, and the wave's top is eaten: odd harmonics of
the bass note, the third leading, while a treble tone riding on the same
bass passes through a stage whose gain is being wobbled by it. That
intermodulation, quiet and tied to the bass, is the "glue".

- **Solving.** Trapezoidal in `lambda`: `lambda = l1 + (T/2)(vm + vm1)`
  with `vm` depending on `lambda` through `im`. One unknown, a monotonic
  equation, two Newton passes. `sinh` is one exponential and its
  reciprocal.
- **Source impedance is the Drive.** `Rs` multiplies `im`: a transformer
  fed from a stiff source hardly distorts until deep saturation, one fed
  from a tube's high impedance does so early and softly. Raising `Rs` and
  the level together is the "pushed" sound; lowering `L0` moves the
  effect up from the sub-bass toward 100 Hz.
- **One pass.** At four times the rate a sample moves the flux by far less
  than `ls`, so a single Newton pass from the last flux is enough, for a
  full-scale bass note into an `ls` of 0.0007. That `ls`, with a corner of
  6 Hz, gives 40 Hz at half scale a third harmonic 19 dB under the note, and
  2 kHz none above -100 dB.
- **The top as a sheen.** The output transformer's leakage against its
  windings' capacitance, as a second-order low-pass at 28 kHz run at four
  times the rate, its `Q` from 0.71 to 1.3 with the amount of iron, lifts
  18 kHz by a few tenths of a decibel against 1 kHz before the band ends.
- **Hysteresis.** Real iron has memory: the flux lags the current, which
  adds a little third harmonic at every level, even the smallest (a clean
  transformer is never quite clean), and makes the small-signal
  inductance lower than the mid-level one, so very quiet bass is slightly
  thinner. The Jiles-Atherton model of `TAPE.md`, section 3, serves as it
  stands in place of `im(lambda)`, with its own solver; Holters and
  Zölzer's paper cited there treats exactly this case. It costs three to
  five times the memoryless core and is the quality step to offer.
- **The top.** Leakage inductance and winding capacitance make a
  second-order low-pass above the band, at 25 to 80 kHz with a `Q` of 0.5
  to 1.5, depending on the load: under-damped, a lift of a decibel or two
  at the top of the band and a ring on transients; over-damped, a soft
  roll-off from 10 kHz. A linear filter, matched by section 12.1 so that
  its response below Nyquist is true, or run inside the oversampled
  region.
- **Leaning the other way.** DC through the primary (a single-ended tube
  stage's standing current) offsets the flux, so one half of the wave
  saturates before the other: even harmonics from the iron. An offset
  added to `lambda` is the whole model of it.

A gyrator-capacitor wave digital model with these parts is in Paiva,
Pakarinen, Välimäki and Tikander, "Real-time audio transformer emulation
for virtual tube amplifiers", EURASIP Journal on Advances in Signal
Processing, 2011. Cost: about 40 operations a pass; at twice the rate
with two passes, about 200 a sample a channel; with Jiles-Atherton, 600 to
1000.

### 17.4 A class-A amplifier with feedback

A discrete transistor amplifier of the console kind runs its output
device in class A and wraps the stage in negative feedback. Feedback
divides the stage's distortion by the loop gain for as long as there is
gain to spare: below the rails the stage is far cleaner than a tube, with
a second harmonic of 0.02 to 0.3% that rises in proportion to level, and
at the rails the loop runs out and it clips abruptly. Its curve is
therefore nearly straight with a hard knee, the opposite of a tube's long
bend:

```
y = u / ( 1 + abs(u)^p )^(1/p),    u = x + a2 x^2,    p = 4 to 8,  a2 = 0.02 to 0.05
```

(`p = 2` is the familiar soft curve; higher `p` is straighter and then
sharper.) Its character is in what surrounds it: an input and an output
transformer (17.3), the second lightly loaded so that the top rings a
little, and a slew limit in the driver that softens very fast edges. The
amplifier's curve has no closed-form antiderivative for general `p`; it
is tabulated with its antiderivative for first-order ADAA and run at
twice the rate.

### 17.5 Loudness that does not move

A stage whose Drive makes it louder is judged by its loudness, not its
color. Each stage's output is scaled so that a reference signal (pink
noise at the working level, or a set of test sounds) leaves as loud as it
entered, by the K-weighted measure of `QUALITY_RESEARCH.md`, section 9.8:
the make-up is a function of Drive, measured once when the stage is
designed and stored as a short table. Compensation by the curve's
small-signal slope is not enough, since a saturating stage is quieter
than its slope says and an expanding one louder. An Amount control is a
crossfade between the stage and a clean path delayed by exactly the
stage's latency (`QUALITY_RESEARCH.md`, section 4.2: this is the case
where the linear-phase half-band earns its cost), or the two comb.

A working level is part of the design. Analog stages are built around a
nominal level some 18 to 20 dB under their clipping point; a model
chooses the digital level that stands for it (for example an RMS of -18
dB of full scale as the stage's zero), and every track's stage then
answers the same way to the same fader.

## 18. Pan, Width and Summing

- **The pan law.** A mono source placed by `L = cos(theta)`, `R =
  sin(theta)`, `theta` from 0 to a quarter turn, keeps its power constant
  across the field and stands 3 dB down in each channel at the center.
  Linear gains `1 - p` and `p` keep the summed amplitude constant and
  stand 6 dB down, so the source dips in loudness at the center in stereo
  but is level when the mix is summed to mono. The compromise used by
  many consoles is the geometric mean of the two, 4.5 dB down. In a mix
  made for stereo the constant-power law is the one that sounds even as a
  modulator sweeps the pan.
- **Smoothing.** Pan is a pair of gains and zippers like any level; a
  smoother of 5 to 20 ms, or a ramp across the block. Swept at audio rate
  it is amplitude modulation of each channel with sidebands, which is a
  sound of its own and needs no protection beyond the instrument's.
- **A stereo source** is balanced, not panned: one side is turned down
  and the other left alone, or the pair is rotated. Width is the side
  signal's gain: `M = (L + R) / 2`, `S = (L - R) / 2`, out `M + w S` and
  `M - w S`; zero is mono, one is as it came, above one is wider and
  loses mono compatibility in proportion.
- **Mono below a frequency.** Bass that differs between the channels
  cancels in mono and wastes headroom; a first-order high-pass on the
  side signal at 100 to 150 Hz keeps the low end centered and costs three
  operations.
- **Sums.** `N` unrelated tracks sum in power, `10 log10 N` decibels above
  one; `N` copies of one sound sum in amplitude, `20 log10 N`. Thirty-two
  tracks at the same level are 15 dB hotter than one, so a mixer either
  starts its faders with that much room or the bus that sums them works
  at a level 15 to 20 dB under full scale. Floating-point sums do not
  clip on the way, so the room is needed only where a nonlinear stage or
  the output's ceiling reads the level.
- **A stage on a bus sees the sum.** A character stage or a compressor on
  a bus intermodulates the tracks it carries, which is the point of
  putting it there; the same stage on each track does not. Both are
  wanted, and they are not interchangeable.

## 19. Summary of Costs

| Effect | Operations a sample (stereo out) | Memory at 48 kHz |
| --- | --- | --- |
| Chorus, 3 voices, cubic | 40 to 60 | a few KB |
| BBD chorus model | 80 to 160 | a few KB |
| Flanger, 4 combs a channel | 30 to 50 | under 4 KB |
| Phaser, 8 stages | 40 to 80 | none |
| Tremolo, auto-pan | under 10 | none |
| Rotary speaker | 60 to 150 | under 64 KB |
| Freeverb-style | about 50 | about 100 KB |
| Dattorro plate | about 60 | under 100 KB |
| 16-line FDN | 100 to 200 | 200 KB to 1 MB |
| Spring | 120 to 240 | under 200 KB |
| Telephone | 20 to 40 | none |
| Stutter | under 20 | about 1 MB for several seconds |
| Parametric EQ, 4 bands | 40 | none |
| Spectral band filter, 12 bands | 80 to 120 | small |
| Variance | about 30 | under 8 KB |
| Crossed two-line chorus | 40 to 80 | a few KB |
| 32-line FDN with shelves | about 650 | 400 KB |
| Velvet-noise early reflections, 50 ms | about 100 | 10 KB |
| Three-band resonator bank | about 35 (mono) | none |
| Variable-gain tube compressor, 2x | about 160 | none |
| Triode stage, Newton, 4x | about 1200 | none |
| Triode stage, tabulated, 4x | about 250 | 100 to 200 KB, shared |
| Transformer, memoryless core, 2x | about 400 | none |
| Transformer with hysteresis, 2x | 1200 to 2000 | none |
| Class-A stage with ADAA, 2x | about 80 | a table of a few KB |
