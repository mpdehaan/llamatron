# Modulators: Chaos, Function Generators, Shift Registers, Bouncing Balls and Swarms

A chapter on modulation sources beyond the periodic LFO: chaotic systems, slow jerk circuits, the function generator,
the random looping shift register, the bouncing ball, coupled oscillators, smooth random sources, envelope followers,
and the modulation matrix that routes them. Each section gives what a musician hears, the mathematics, a numerically
safe way to run it in a real-time callback (no allocation, no locks, bounded, deterministic), open implementations with
their licenses, and the cost. Modulators run at control rate in most uses: once per block of 16 to 64 samples, with
linear interpolation between, which costs almost nothing per sample.

## 1. Integrating Continuous Systems Safely

A chaotic system is a set of ordinary differential equations `dX/dt = F(X)`. In a synthesizer:

- **Integrator.** Fourth-order Runge-Kutta (four evaluations of F a step) is the robust default; at a fixed step h, its
  error is small enough that the attractor keeps its shape. Explicit Euler is cheaper but distorts or destabilizes
  stiff systems (Chua, the double pendulum) unless h is tiny. A step of about 0.005 to 0.01 time units suits Lorenz and
  Rössler.
- **Speed.** The musical rate is how many time units pass a second: `h * steps_per_second`. Run a fixed number of RK4
  steps per control block and scale h with the Speed control (within the stable range), or vary the number of steps
  per block for very high speeds.
- **Normalization.** Each attractor's outputs are rescaled to ±1 by its known extents (Lorenz with the classic
  parameters: x and y within about ±20 and ±27, z from 0 to about 50).
- **Escape and reset.** After every step, if any state is not finite or exceeds a bound (several times the attractor's
  extent), the state is reset to the seed point. Parameter changes can push a system out of its basin; the reset keeps
  the output bounded whatever a person does.
- **Determinism.** The seed point and any noise come from a fixed seed, so that renders repeat exactly; the state is
  never restarted by a note unless asked.
- **Precision.** Double precision for the state; chaotic divergence amplifies rounding, which is harmless (the output
  is still on the attractor) but means two machines differ unless the arithmetic is identical; with the same code and
  no fused-multiply-add differences, results repeat.

## 2. The Chaotic Systems

| System | Equations | Classic parameters | Character |
| --- | --- | --- | --- |
| Lorenz (1963) | `x' = σ(y - x)`, `y' = x(ρ - z) - y`, `z' = xy - βz` | σ = 10, ρ = 28, β = 8/3 | two lobes, flips between them irregularly |
| Rössler (1976) | `x' = -y - z`, `y' = x + a y`, `z' = b + z(x - c)` | a = 0.2, b = 0.2, c = 5.7 | smooth spiral with occasional excursions out |
| Chua's circuit | `x' = α(y - x - h(x))`, `y' = x - y + z`, `z' = -β y` | α = 15.6, β = 28, `h(x) = m1 x + (m0 - m1)(|x + 1| - |x - 1|)/2`, m0 = -1.143, m1 = -0.714 | the electronic double scroll |
| Thomas (1999) | `x' = sin y - b x`, `y' = sin z - b y`, `z' = sin x - b z` | b ≈ 0.208186 | slow, symmetric, labyrinthine |
| Double pendulum | Lagrangian equations of two linked pendulums | equal masses and lengths, energy above the chaotic threshold | swings and sudden flips |
| Lotka-Volterra | `x' = αx - βxy`, `y' = δxy - γy` (two species) | any positive values | periodic, not chaotic: predator and prey cycles |

Notes:

- **A "Chaos" amount** that moves from a near loop to full chaos is most naturally a sweep of one parameter through a
  period-doubling route. In Rössler, c from about 2.5 (a single loop) through 3.5 (period two) and about 4.2 (period
  four) to 5.7 (chaos); in Lorenz, ρ near its periodic windows (around 100) gives loops, 28 full chaos, below about 24.7
  the motion settles to a fixed point. Rössler's route is the smoothest to map to a control.
- **Lotka-Volterra** with two species is a family of closed orbits, never chaotic; four competing species
  (Vano, Wildenberg, Anderson, Noel and Sprott, "Chaos in low-dimensional Lotka-Volterra models of competition",
  Nonlinearity 2006) give chaos. Two-species predator and prey is still a useful, gently lopsided cycle.
- **The double pendulum** is stiff at high energy (fast flips); RK4 with a small step, and a little damping to keep
  energy from creeping upward numerically, keeps it well behaved.
- **Others kept for later**: Sprott's jerk systems, Aizawa, Halvorsen, Dadras, the logistic map `x → r x (1 - x)` and
  Hénon map (discrete, so clocked rather than integrated), the Duffing oscillator (driven, so its drive frequency is a
  musical rate), and the rungler (an 8-bit shift register clocked by one oscillator with its input from another, its
  top three bits a DAC that modulates both: a stepped, semi-repeating pattern).

Cost: RK4 is four evaluations of three equations, about 60 to 100 operations a step; at one or two steps per 32-sample
block, about 3 to 6 operations a sample.

### 2.1 Each system measured, for a Speed and an Amount

A modulator made from one of these needs four facts the equations do not
show at a glance: how large each output gets (to scale it to ±1), how
long a turn takes (to make Speed mean a rate), which parameter leads from
a loop to chaos and where, and where the system escapes. The figures
below were found for this chapter by fourth-order Runge-Kutta runs of
1500 to 4000 time units after a warm-up, the largest Lyapunov exponent
by the separation of two paths started 1e-8 apart and renormalized each
step. A positive exponent is chaos; zero, a loop; negative, rest.

**Lorenz**, sigma 10, beta 8/3, stepped at 0.005:

| rho | Behavior | x | z | Exponent |
| --- | --- | --- | --- | --- |
| 20 | comes to rest on one side | 7.1 | 19 | -0.16 |
| 28 | chaos, two lobes | ±19.3 (y ±26.5) | 2 to 47 | 0.91 |
| 60 | chaos | ±29 | 17 to 97 | 1.41 |
| 100 | a loop (a periodic window) | -34 to 26 | 53 to 145 | 0.00 |
| 160 | a symmetric loop | ±40 | 104 to 217 | 0.00 |
| 166.2 | loops broken by bursts | -53 to 50 | 59 to 268 | 0.67 |
| 200 | chaos | ±51 | 108 to 291 | 1.49 |

At rho of 28 a turn round a lobe takes 0.75 time units, the path changes
lobe 0.58 times a time unit on average, and two paths part e-fold in 1.1
units, hardly more than one turn. Lorenz has no gentle road from a loop
to chaos near its classic setting: below about 24.7 it comes to rest and
above it is at once fully chaotic. The gentle road is higher up. At 160
the path is a steady loop; just past 166 the loop begins to be
interrupted by bursts, rare at first and more frequent as rho rises (the
intermittency of Manneville and Pomeau, "Intermittency and the Lorenz
model", Physics Letters A, 1979, who place its onset near 166.07); by
166.2, measured here, the exponent is already 0.67. An Amount on Lorenz
is rho from 160 to about 167, most of its travel spent between 166 and
167, the outputs divided by the ranges of the table, which change by a
third across it, and `z` centered on its own middle.

**Rössler**, a and b 0.2, stepped at 0.01. A turn takes 5.75 to 5.86
time units at every setting up to 9, so Speed needs no correction as the
Amount moves:

| c | Behavior | x | y | z up to | Exponent |
| --- | --- | --- | --- | --- | --- |
| 2.5 | one loop | -3.7 to 4.7 | -4.4 to 3.1 | 3.2 | 0.00 |
| 3.5 | a loop of two turns | -5.6 to 7.1 | -6.6 to 4.8 | 8.2 | 0.00 |
| 4.2 | a loop of four or more turns | -6.7 to 8.5 | -8.0 to 5.8 | 12.3 | 0.00 |
| 5.0 | chaos | -8.0 to 10.1 | -9.5 to 6.9 | 17.6 | 0.07 |
| 5.7 | chaos | -9.1 to 11.4 | -10.8 to 7.8 | 22.9 | 0.07 |
| 9 | chaos | -14.3 to 17.5 | -16.9 to 12.3 | 52.5 | 0.08 |
| 18 | a loop of three turns (a window) | -23 to 29 | -28 to 20 | 91 | 0.00 |

The ranges of `x` and `y` grow in proportion to `c`, about `-1.6 c` to
`2 c`, so they are scaled by `c` as it moves. `z` lies near zero for most
of each turn and leaps once a turn by an amount that differs every time:
it is the source for "now and then leaps out", best offered as it is,
scaled to its peak, not centered. Its exponent is small: paths part
e-fold only in 14 time units, more than two turns, which is why Rössler
sounds like a loop that will not quite repeat. Amount is `c` from 2.5 to
9, with the window near 18 kept out of reach.

**Chua**, beta 28, m0 -1.143, m1 -0.714, stepped at 0.005. A turn takes
about 1.46 time units:

| alpha | Behavior | x | z | Exponent |
| --- | --- | --- | --- | --- |
| up to 10 | at rest, off center at x = 1.5 or -1.5 | | | negative |
| 10.5 to 13.6 | a loop round one of the two points, doubling as alpha rises | 0.8 to 2.1, widening to -0.1 to 2.2 | -3.6 to 1.2 | 0.00 |
| 14 to 14.3 | chaos on one side only: a single scroll | -0.5 to 2.2 | -3.6 to 1.5 | 0.28 to 0.41 |
| 14.6 to 18 | the double scroll | ±2.3 (y ±0.4) | ±3.7 | 0.14 to 0.73 |
| 19 and above | escapes to infinity | | | |

Chua's road is the most musical of the three: rest, a loop, a loop of
two, one-sided chaos, then the path begins to cross to the other side.
But it is the one that escapes, and inside the double scroll there are
narrow settings where it nearly locks (15.3 to 16, the exponent falling
to 0.14). Amount is alpha from 10.5 to 18, and the guard of section 1 is
not a formality here: a route that pushes alpha past 18.5 loses the path
within a few turns. Which side a one-sided loop sits on is decided by
the seed, so `x` below 14.6 has a steady offset of either sign; `y`,
which has none, is the output to offer first.

**Thomas**, stepped at 0.05. Slow: a turn takes 13 to 30 time units.

| b | Behavior | Each of x, y and z | Exponent |
| --- | --- | --- | --- |
| 0.33 | at rest, off center | 2.29 | negative |
| 0.30 to 0.22 | one loop, off center | 1.5 to 2.9, widening to -0.8 to 3.7 | 0.00 |
| 0.208 | weak chaos | -1.1 to 3.8 | 0.01 |
| 0.20 to 0.11 | mostly loops, of many shapes, with narrow chaotic stretches (0.18) | ±3.5 to ±4.8 | 0.00, or 0.04 |
| 0.09 to 0.06 | mostly chaos | ±6 to ±9 | 0.06 to 0.12 |
| 0.03 | chaos, wandering widely | ±16 | 0.16 |
| 0 | an unbounded wander | grows without limit | 0.10 |

Thomas does not go from order to chaos along one road: loops and chaos
alternate all the way down, and the range grows as `b` falls, roughly as
`0.6 / b`. As an Amount it is less a dial from tame to wild than a row of
different patterns, each steady while `b` holds still; that is its use.
It is the one system here whose three outputs are alike in range and
character, each the same motion a third of a turn apart. `b` is held
between 0.3 and 0.04 and the outputs divided by `0.6 / b`.

**The double pendulum**, two equal masses on two equal arms of length
`l`, angles `t1` and `t2` from the vertical, `w1` and `w2` their rates,
`D = t1 - t2`:

```
den    = l ( 3 - cos(2 D) )
dw1/dt = ( -3 g sin(t1) - g sin(t1 - 2 t2) - 2 sin(D) l ( w2^2 + w1^2 cos(D) ) ) / den
dw2/dt = (  2 sin(D) ( 2 l w1^2 + 2 g cos(t1) + l w2^2 cos(D) ) ) / den
```

It has no friction, so its energy is its Amount: released from rest with
both arms at an angle `a` (g 9.81, l 1, stepped at 2 ms),

| Release angle, radians | Behavior | Largest rates, rad/s | Exponent, per second |
| --- | --- | --- | --- |
| 0.5 | regular swinging | 1.3 and 2.1 | 0.01 |
| 1.0 | regular swinging | 2.1 and 4.1 | 0.01 |
| 1.5 | chaos; the lower arm goes over the top | 7.4 and 10.4 | 0.86 |
| 2.0 to 3.0 | chaos | 9 to 11 and 13 to 15 | 1.1 to 1.3 |

- The lower arm turns over and over, so the angles themselves grow
  without limit; the outputs are the sines and cosines of the angles, or
  the two rates divided by their largest values.
- Runge-Kutta loses energy slowly (5e-5 of a joule for each kilogram
  over 400 seconds here), harmless in itself, but a modulator runs for
  an hour. The energy is worked out every few hundred steps and the two
  rates scaled by one factor to restore it; a moved Amount changes the
  target energy and the same scaling carries the pendulum there over a
  second or two, without a jump.
- Speed scales time: the pendulum at `l` of 1 swings in about two
  seconds, and a Speed of `s` steps `s` seconds of it for each second.

**Predator and prey with four species** (the paper cited above):
`dx_i/dt = r_i x_i (1 - sum over j of a_ij x_j)` with

```
r = ( 1, 0.72, 1.53, 1.27 )
a = ( 1     1.09  1.52  0    )
    ( 0     1     0.44  1.36 )
    ( 2.33  0     1     0.47 )
    ( 1.21  0.51  0.35  1    )
```

is chaotic, gently: an exponent of 0.019 measured here (the paper gives
0.0203), a turn every 33 time units, the four populations staying within
0.17 to 0.59, 0.18 to 0.74, 0.00 to 0.36 and 0.16 to 0.55. Every output
is positive and bounded by construction, which no other system here
offers: it needs no guard beyond keeping each population above a tiny
floor (a species at exactly zero stays there). The third species comes
close to dying out and recovers, a slow near-silence that is the
system's signature. Stepped at 0.05.

**What the measurements say about a Speed and an Amount.**

- Speed is time units a second, and for a turn to mean the same on every
  system it is divided by the system's turn length: 0.75 for Lorenz, 5.8
  for Rössler, 1.46 for Chua, about 20 for Thomas, 33 for the four
  species. Then a Speed of one cycle a second is one turn a second
  whichever is chosen.
- The step stays fixed in time units and the count of steps follows the
  Speed, as section 3.4 does for the slow circuits: a fixed grid, the
  output a straight line between grid points, the same in real time and
  in an export.
- An Amount cannot be the same kind of thing on each. It is a road from
  a loop into chaos on Rössler, Chua and the high Lorenz; a row of
  patterns on Thomas; the energy of the pendulum; and absent on the four
  species unless one growth rate is moved. Saying so on each one's page
  is better than a dial that means something different, unannounced.
- Every range above moves with the Amount, so scaling by a fixed number
  either clips at one end or wastes the range at the other. The scale is
  a function of the Amount, stored as a few points from these tables and
  interpolated.
- Parts of every road are windows where chaos gives way to a loop. They
  are narrow, and a slowly modulated Amount crosses them; they are part
  of the instrument, not a fault to be smoothed away.

## 3. Slow Jerk Circuits

A jerk system is a single third-order equation `x''' = J(x, x', x'')`, the simplest form of chaos and the easiest to
build as an analog circuit of three integrators and one nonlinearity. Sprott ("Some simple chaotic jerk functions",
American Journal of Physics 1997) found `x''' = -A x'' + x'² - x` chaotic at A = 2.017. Sprott ("A new class of
chaotic circuit", Physics Letters A 266, 2000, 19-23) gives the family `x''' = -A x'' - x' + G(x)` with
piecewise-linear G, among them `G(x) = -B x + C sgn(x)`: a two-lobed attractor that circulates around one center,
then the other, switching between them at irregular times. Very slow motion, from tens of seconds to tens of minutes
a cycle, is the same circuit with large capacitors and resistors.

### 3.1 The Circuit

Four op-amp stages. Stage 1 is an inverting integrator (capacitor `Cx`) whose output is `x`. From `x`, a resistor
`Rxw` charges a passive node `w`, held by a capacitor `Cw` to ground. From `w`, a path of resistance `K` returns to
stage 1's summing input, and a resistor `Rwy` feeds stage 2, an inverting integrator (`Cy`) whose output is `y`.
Stage 3 inverts `y` with gain `g = Rf/Ri`, giving `z = -g y`. Stage 4 is a comparator, open loop against ground,
whose output `Q` sits at one rail while `z < 0` and at the other while `z > 0`. Both `z` (through `Rzi`) and `Q`
(through `Rq`) return to stage 1. With a knob as a variable resistor inside `K`, the fastest version below at the
knob's lowest is `y''' + 0.6 y'' + y' + y = 0.2128 Q(y)`: Sprott's form with `A ≈ 0.6` and `G(Y) = -B Y + C sgn(Y)`.

Three versions, the slower made by scaling the resistors:

| Version | Cx | Cw | Cy | K (fixed + knob) | Rxw | Rwy | Rzi | Rq | g | B |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Slow | 2 µF | 50 µF | 1 µF | 100k + 10k | 100k | 100k | 1M | 4.7M | 1 | 1.00 to 1.15 |
| Slower | 2 µF | 50 µF | 1 µF | 1M + 100k | 1M | 1M | 6.8M | 14.7M | 1 | 1.47 to 1.70 |
| Slowest | 2 µF | 40 µF | 1 µF | 10M, no knob | 10M | 10M | 68M | 100M | 1.5 | 1.97 |

The knob raises B. A larger g in the slowest version (2.2, then 3.3) shortens its cycle and then makes it periodic.

### 3.2 The Equations

The state is the charge voltage on `Cx` (`Vcx`), the node `w`, and the charge voltage on `Cy` (`Vcy`). The op-amps'
outputs saturate, and while one is at its rail its summing node leaves virtual ground: the integrator's output is the
charge clipped, and the summing node carries the difference.

```
sat(v) = clamp(v, -10, +10)                 # the linear stages' swing, in volts
x = sat(Vcx);  vx = x - Vcx                 # vx is 0 unless stage 1 is at a rail
y = sat(Vcy);  vy = y - Vcy
z = sat(-g y)
Q = +11.38 if z < 0 else -10.64             # the comparator's rails, as measured on one build
K = Kfixed + Kknob * knob                   # knob from 0 to 1

dVcx/dt = -[ (z - vx)/Rzi + (Q + bias - vx)/Rq + (w - vx)/K ] / Cx
dw/dt   =  [ (x - w)/Rxw + (vx - w)/K - (w - vy)/Rwy ] / Cw
dVcy/dt = -(w - vy) / (Rwy Cy)
```

The saturation is part of the instrument, not a nicety. Without it only the fastest version stays bounded: the
slower two are linearly more unstable (their larger B) and run off to infinity, the rails holding them in the
circuit. The middle version spends about 4% of its time at a rail and the slowest about 32%, the slowest's `z` coming
out squarish, with long flat tops. A model that only slows the fastest version down cannot sound like the others.

The outputs are `x`, `y` and `z` (`-y`, clipped, where g is 1). Their ranges, to divide by for -1 to +1:

| Version | x | y | z |
| --- | --- | --- | --- |
| Slow | ±2.8 | ±6.0 | ±6.0 |
| Slower | ±7 | ±10 | ±10 |
| Slowest | ±6.5 | ±10 | ±10 |

### 3.3 Behavior

Simulated by RK4 over 10⁵ to 10⁷ seconds, a cycle being the mean time between two switches of lobe:

- **Slow**: a cycle of about 21 seconds; time on a lobe irregular, from 3.5 to 19 seconds between the 10th and 90th
  percentiles; two starts a hair apart part ways with an e-folding time of about 8 seconds; never at a rail.
- **Slower**: about 106 to 134 seconds across its knob, chaotic for most of it, one or several turns a visit; at the
  knob's top it locks into a periodic 65-second cycle. Its fine behavior depends on the rails: at ±10.5 to ±10.8 V
  it turns periodic, so it differs from one built unit to the next.
- **Slowest**: about 31 minutes, chaotic.

**The knob weights the lobes only weakly.** In the fastest version the share of time on the upper lobe moves from
about 54% to 56% across the knob, and that little comes only from the comparator's unequal rails; in the middle
version the knob mostly changes the time a visit takes. Outside the knob's range the circuit sticks on one lobe or
turns periodic, so the knob is clamped to its range.

**A bias on the comparator's rails** weights the lobes strongly: an offset added to `Q` (one resistor into stage 1's
summing node) of -1.5 V to +1.5 V moves the upper lobe's share from 36% to 67% in the fastest version, 47% to 75% in
the middle one and 37% to 84% in the slowest, every version staying chaotic at every bias (two starts a hair apart
always parting) and its cycle near its own: the fastest 18 to 21 seconds, the middle 111 to 133, the slowest 31 to
39 minutes. At a bias of zero the circuit is exactly the one above.

### 3.4 Running It in Real Time

- **A fixed clock.** A chaotic system magnifies any difference, so the circuit is stepped on a time grid of its own,
  never the sample rate's or a chunk's: otherwise real-time playback and an export would part ways within minutes.
  RK4 at 2.5 ms for the fastest, 25 ms for the middle and 250 ms for the slowest (results unchanged from 1 to 50 ms
  in the fastest); each sample reads a straight line between grid points, so nothing it moves steps. The system is
  not stiff, so no implicit method is needed; it is dissipative, so symplectic methods do not apply. Over minutes no
  integrator, nor the circuit, follows one exact path: what is kept is the statistics and the bounds.
- **The same on every computer.** f64 and plain `+ - × /`, `min` and `max` only, never a fused multiply-add or a
  reordering, so that IEEE arithmetic gives the same bits everywhere. A setting moved by modulation is read at grid
  times.
- **Seeding.** Start from `(0, w0, 0)`, `w0` drawn in ±0.03 V from the instrument's, the slot's and the circuit's
  seed, then run two to six cycles of warm-up so the circuit starts on its attractor rather than in the slowest
  version's half-hour spiral outward (under a millisecond).
- **Starting mid-song**: step forward from the song's start, about 12 ms for ten minutes of the fastest version.
- **Guard**: with the rails, `|x|, |y| ≤ 10` and `|w| ≲ 1.5`. A value not finite, `|w| > 12` or `|Vc| > 30` restarts
  the circuit from its seed with a counter mixed in. `K` never falls below its fixed part.
- **Cost**: about 50 ns an RK4 step, so about 25 µs a second of sound per instrument for all three circuits.

### 3.5 Open Implementations

An open derivation of the fastest version from its schematic is published without a license, so only its ideas are
used. A port to the open VCV Rack platform (CC0-1.0) holds that engine, its two slower versions being the fastest
slowed by fixed factors rather than their own circuits.

## 4. The Function Generator

A function generator produces rise-and-fall shapes: a ramp up over a rise time, down over a fall time, looping (an
LFO), once per trigger (an attack-decay envelope), or held while a gate is high (attack-release). Its controls:

- **Rate and Slope.** The period, and the share of it spent rising (0 % a falling saw, 50 % a triangle, 100 % a rising
  saw).
- **Shape (bend).** Each segment curved from logarithmic through linear to exponential: a waveshaper on the segment's
  phase, such as `(exp(k p) - 1)/(exp(k) - 1)` with k from negative to positive.
- **Smoothness.** One way a low-pass (rounding toward a sine), the other a wavefolder (adding harmonics): one control
  spanning dull to bright.
- **Several related outputs.** Four outputs with different shapes, phases (each shifted by a share of the cycle) or
  frequency ratios (each a ratio of the base rate), spread by one control, so one module gives a family of related
  modulations.
- **At audio rate** the same generator is an oscillator; its slope and shape changes must narrow at high frequencies
  to keep the corners from aliasing (BLAMP corrections or a limit on slope sharpness by frequency).

`pichenettes/eurorack`, `tides2/` (MIT) is a complete open function generator of this kind, with ramp generation,
shaping, output relations and its audio-rate anti-aliasing. Cost: a phase, a shaping curve or table read per output,
about 10 to 20 operations an output, at control or audio rate.

## 5. The Random Looping Shift Register

A shift register of 8 or 16 bits rotates one place at each clock; the bit that falls off the end comes back in at the
start, possibly flipped. A "Change" control is the probability of flipping: at zero the pattern loops exactly (a fixed
melody or rhythm of the register's length); at one half it is random; at one the bit always flips, so the loop
inverts each pass and repeats every two lengths. Between, the loop evolves slowly, keeping most of its shape. The
output is the register's top bits as a number (a DAC), scaled to a modulation range, and individual bits or bit
combinations as gates. The open-hardware random looping sequencer of the 2010s made this the popular way to generate
"almost repeating" melodies.

A related idea in `pichenettes/eurorack`, `marbles/random/random_sequence.h` (MIT): a loop of stored random values
replayed with a "déjà vu" probability of replacing each with a fresh draw, and the loop length chosen separately; and
`marbles/random/lag_processor.cc` for smoothing the steps. Cost: a few integer operations per clock.

### 5.1 One loop read at several speeds

A loop of random steps offered at its own speed and at twice, four times
and half of it gives four related lines from one pattern: the same
contour as a melody, its diminution and its augmentation. They stay in
step only if all four are readings of one position:

- **One counter.** The loop has a position counted in steps and fraction
  from the song's start, `P = beats elapsed x steps a beat`. The reading
  at a ratio `m` is step `floor(m P) mod N` of the loop. All four change
  on a common grid (the fastest's), the slower ones on every second,
  fourth and eighth of its ticks, and none can slip against another. At
  a ratio of one half each step lasts two of the base's and a loop takes
  twice as long, so its position needs the whole count of `P`, not `P`
  wrapped to the loop's length.
- **Change happens to the loop, not to a reading.** When a step is
  redrawn (the Change probability, tested once each time the base
  reading passes that step), every reading sees the new value when it
  next arrives there. The faster readings meet a changed step sooner
  and more often; the slowest is the last to hear of it.
- **Deterministic from the position.** Whether step `i` is redrawn on
  pass `n`, and to what, is a function of the seed, `i` and `n`, drawn by
  hashing them and not by advancing a generator, so that starting the
  song in the middle gives the loop it would have had. With a generator
  the loop's state at bar 64 depends on having played bars 1 to 63.
- **Change as a destination.** A route may move the probability each
  pass; it is read at the moment each step is tested.
- **Edges.** A step is a jump; where a reading moves a level or a
  cutoff it passes the slew of `QUALITY_RESEARCH.md`, section 10, and
  where it moves pitch it is left sharp.

Cost: a hash for each step tested and four table reads at the control
rate; nothing a sample. The one-oscillator form of the same idea, an LFO
with lanes at whole ratios of one phase, is in `QUALITY_RESEARCH.md`,
section 10.1.

## 6. The Bouncing Ball

A ball dropped from height h with a coefficient of restitution e (0 to 1) bounces with heights `h e^(2k)` and intervals
`t_k = t_0 e^k`, the first interval `t_0 = 2 sqrt(2 h / g)`; it comes to rest after a total time `t_0 / (1 - e)`. As a
modulator: a trigger at each bounce (an accelerating ratchet), the ball's height as a continuous output (a falling,
rhythmic sweep), and the bounce number as a step value. Controls are the drop height (sets the first interval, best
expressed directly as a time or a tempo division), the restitution (how quickly the bounces shrink and speed up), and
gravity as a scaling. It restarts at each note. Exact in closed form: the time of the k-th bounce is
`t_0 (1 - e^k)/(1 - e)`, so no integration is needed and the result does not depend on block boundaries. Cost: a
comparison and a few multiplies per block.

## 7. Coupled Oscillators: the Kuramoto Model

N oscillators with natural frequencies `ω_i` pull each other into step:
`dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j - θ_i)` (Kuramoto, 1975). Below a critical coupling (for a spread of natural
frequencies with density g, `K_c = 2 / (π g(0))`) they drift independently; above it a growing share locks together;
the order parameter `r e^{iψ} = (1/N) Σ e^{iθ_j}` measures how synchronised they are (0 none, 1 all). Moving K slowly
across `K_c` makes four slow LFOs drift into step and back out. The mean-field form is cheap: compute `r` and `ψ` once a
step, then `dθ_i/dt = ω_i + K r sin(ψ - θ_i)`, so N oscillators cost O(N), not O(N²). Euler integration at control rate
is adequate because the dynamics are slow and smooth. Outputs are `sin θ_i` (or other shapes of each phase) and `r`.
Cost: a few operations per oscillator per block.

## 8. Smooth Random, Noise and Followers

- **Smoothed random.** New random targets at a rate, approached through a one- or two-pole smoother (`marbles/random/
  lag_processor.cc`, MIT), or interpolated by a cosine; a two-pole smoother keeps the derivative continuous, so the
  modulation never kinks.
- **Pink and brown noise.** Pink (1/f) noise by the Voss-McCartney algorithm (several random generators updated at
  octave-spaced rates and summed) or by filtering white noise with a few one-poles (Paul Kellett's published
  coefficients); brown by integrating white noise with a slight leak. As slow modulators, they wander naturally.
  `sst-basic-blocks/dsp/PinkNoise.h` and `CorrelatedNoise.h` (GPL-3.0-or-later).
- **Envelope followers.** A rectifier (absolute value or square) and a one-pole with separate attack and release
  coefficients (`|x| > y ? attack : release`), or an RMS follower over a window; outputs a level from the audio for
  ducking, auto-wah and "envelope to anything".
- **Slew limiters.** A maximum rate of change in each direction, the analog "lag" or "portamento" processor, turning
  steps into ramps.

### 8.1 From the Faust libraries: noise of any color, and simplex noise

- **Colored noise** (Faust's `fi.spectral_tilt` and `no.colored_noise`, STK-4.3; after Smith and Smith,
  arXiv 1606.06154): white noise through a cascade of `N` first-order sections, poles at `w0 r^i` and zeros at
  `w0 r^(i - alpha)`, `r` spacing them evenly in log frequency, each prewarped: any slope `alpha` from -1 to 1 over a
  chosen band, from brown through pink to violet, with its level fitted so each color is as loud. Three to six
  sections, 10 to 20 operations. The backend has no pink or colored noise today. For SYN-21's noise drums and snare
  wires, SYN-36's Breath, Tape's hiss and SYN-56's random source.
- **Simplex noise** (`no.simplex1`, noises.lib, MIT with an ISC notice): a bounded, smooth, seeded random function of
  time, with no filter and no time to settle, where section 8's smooth random is filtered. For SYN-80, SYN-96's drift
  and SYN-56.

## 9. The Modulation Matrix

A list of routes, each a source, an optional scaling "via" source, a destination and an amount. Practical points for
a callback:

- **Compiled routes.** Routes are resolved to indices into a source array and a destination array when the instrument
  is built, empty routes dropped, so the run-time loop is a flat list of multiply-adds.
- **Rates.** Sources evaluated at control rate (LFOs, envelopes, modulators) and sources at audio rate (oscillators
  used as modulators) are separated: control-rate routes are summed once a block and interpolated, audio-rate routes
  per sample only where present.
- **Units.** Each destination has a natural unit (pitch in semitones, cutoff in octaves, levels in decibels or linear,
  times in octaves of their value) so that one amount scale feels even across destinations.
- **Smoothing.** Destinations that click when stepped (levels, pan, delay times) take a smoother after the summation.
- **Per-voice and global.** A note's own sources (its envelopes, velocity, key) are per voice; global sources (an
  LFO shared by the instrument, a chaotic modulator) are computed once and read by every voice.
- `sst-basic-blocks/mod-matrix/` (GPL-3.0-or-later) is an open, header-only matrix designed for real-time use, with
  compile-time-sized storage and per-voice and monophonic routing.

### 9.1 Sources that arrive in steps

Two kinds of source reach a matrix as a staircase: a controller, which
is a message now and then, and a stepped shape (a sample-and-hold, a
held random value, a quantized anything). Left as they come, each step
is a click on any destination that multiplies the sound, and a "zipper"
on any that tunes it.

**A controller is coarse in value and in time.** A 7-bit controller has
128 values, so one step is 1/127 of the range: on a level, a jump of
0.07 dB, which is inaudible once but a buzz when a hand sweeps the
control and sends thirty to a hundred of them a second; on a cutoff
with four octaves of reach, 38 cents a step, plainly a staircase on a
resonant filter. And the steps arrive when the messages do, at the
edges of the host's blocks unless each carries its own time. Three
smoothers, in rising order of quality:

- **A one-pole** of 5 to 20 ms on the value. Simple and always stable;
  it turns each step into a small exponential, so a steady sweep comes
  out with a ripple at the message rate riding on it, smaller the
  longer the smoother and the slower the control then feels.
- **A ramp to each new value** over the time since the last message
  (bounded, 2 to 50 ms): a steady sweep comes out as a straight line
  with no ripple at all, one message late. This is what a sweep was
  before it was sampled into messages, and is the form to prefer.
- **A two-pole, critically damped** follower, for a control that should
  feel weighted: no corner where a ramp starts or stops.

Each is worked out at the control rate and interpolated to the sample
where the destination is one that clicks; the smoothed value, not the
raw one, is what every route reads, so that one controller feeding two
routes moves them together. A controller that is meant to switch (a
pedal, a step count) is not smoothed, and the source says which it is.
Messages are applied at their own time within the block where the host
gives one, since a ramp that starts at a block's edge jitters by up to
the block's length. A 14-bit controller or a pitch bend, with 16,384
values, needs the smoother only for its timing.

**A stepped shape** is softened where it is used, not where it is made
(`QUALITY_RESEARCH.md`, section 10.2): the same shape wants its steps
whole on pitch and rounded on level. The matrix therefore holds the
smoother for each destination, after the sum of that destination's
routes, of a length that belongs to the destination:

| Destination | Smoother after the sum |
| --- | --- |
| Level, pan, mix | 2 to 5 ms, a raised-cosine ramp or a one-pole |
| Cutoff, resonance | 1 to 3 ms |
| Pitch, an oscillator's shape | none, or under 1 ms |
| A delay's time | the delay's own glide (`DELAYS.md`) |

A smoother after the sum also covers what no source's own slew can: two
routes whose steps coincide, and a route's amount changed while a note
sounds. Its length is short enough that an envelope's fastest attack
passes unhurt only if the envelope's own route goes round it; so the
smoother is applied to the stepped and the controller-fed part of the
sum, and envelopes, which are already continuous, are added after.

Cost: one to five operations a sample for each smoothed destination.
Tests: a stepped shape at full depth on the level of a steady sine
leaves no energy above a stated bound outside the sine's own skirt; a
controller swept at a steady rate gives a straight line; the same
performance at two block sizes gives the same samples.

**From the Faust libraries: a smoother whose speed follows the input**
(Faust's `fi.dynamicSmoothing`, filters.lib, MIT; after Andrew Simper's
"Dynamic Smoothing", Cytomic). A critically damped (Q 0.5) two-pole
trapezoidal low-pass whose cutoff each sample is
`base + sensitivity |band| fs / 2`, held under `fs / 8`, where `band` is
its own band-pass output, a measure of how fast the input moves. A slow
sweep or a small jitter is smoothed hard, and a jump is followed at once,
so one setting removes a 7-bit controller's staircase on a slow turn
without the lag a long one-pole gives a quick gesture, in place of the
trade-off the table above makes for each destination. Pitch stays
unsmoothed. One state-variable filter gives both outputs (Faust runs two),
about 8 operations and an absolute value. For SYN-92's three places.

