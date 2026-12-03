# Effects

The FX tab holds four effects side by side, each empty until chosen, applied
in order to the whole instrument's sound after its voices are added together;
where they don't all fit, Left and Right scroll along them. Each has a Mix,
how much of the effect is heard against the sound that went into it.

![The FX tab](../screenshots/synth_effects.svg)

## Drive

Drive shapes the sound by a curve, as an overdriven amplifier or a pedal does,
by its Amount. Soft and Warm saturate, rounding the peaks off smoothly; Warm
leans to one side first, so the two halves of the wave are rounded differently
and even harmonics are added, the steady offset the lean leaves being taken
away afterwards. Hard clips the peaks flat. Fold folds the wave back on itself
past full scale, and Wrap wraps it round to the other side, harsh digital
sounds.

Amount changes the tone, not the loudness: each curve is matched so a sound at
a moderate level comes out as loud as it went in. At Amount 0 Drive leaves the
sound untouched.

A curve pushed hard makes harmonics higher than a digital sound can hold,
which fold back down as whistling tones unrelated to the note. Drive keeps
them out: it runs its curve at twice the sample rate, Fold and Wrap at eight
times, and takes each sample as the curve's average over the moment rather
than its value at one instant. Mix blends the shaped sound with the plain one
in step, both delayed alike by a fraction of a millisecond.

## Bitcrush

Bitcrush makes a sound lo-fi. Rate holds each sample for as long as a lower
sample rate would, so high notes alias into metallic tones; each hold falls
where the lower rate puts it, even between samples, so any Rate stays even and
in tune. Bits rounds each sample to fewer bits, which adds a gritty hiss that
follows the sound; one bit gives two levels. Dither, off unless set, adds a
soft, even hiss before the rounding, so a quiet sound or a fading tail sinks
into the hiss instead of breaking up into a buzz and then silence.

## Bax

Bax is a Bass and Treble tone control, after the circuit Peter Baxandall
published in 1952. Bass lifts or cuts everything under about 100 Hz, and
Treble everything over about 10 kHz, each from -15 dB to +15 dB, 0 dB unless
set. The shelves are gentle, 6 dB an octave, as on the circuit, so the sound
stays natural even turned far. Each shelf follows the circuit's own curve to
within a third of a decibel at its deepest, up to the top of the hearing
range. At 0 dB both pass the sound untouched. `Bksp` brings a gauge back to
0 dB, and Mix blends the shaped sound with the plain one.

## MultiTap

MultiTap is a digital delay that plays the sound back at four moments, its
taps, each at its own loudness, so one note becomes a rhythm of echoes: with
the taps on 1/8, 1/4, 1/4d and 1/2, as a new MultiTap starts, a single stab
turns into a falling figure in time with the song.

Sync, on unless switched off, times each tap as a division of the beat that
follows the song's tempo, from 1/32 to 1/1, dotted (`d`) or triplet (`t`);
off, each tap's time is in milliseconds, from 1 to 4000. Time change says how
a tap reaches a new time, as a synced tap does when the tempo moves: Fade, as
a new MultiTap starts, crossfades from the old echo to the new one without a
click or a bend, and Glide slides the echo there, bending its pitch on the way
as a tape echo does.

Each Tap row has three cells: a switch, its time and its level. Left and Right
move between them, Space or ENTER turns the switch, which silences the tap
while keeping its level, and `[` and `]` step the time or level under the
cursor.

Feedback from chooses the tap sent back into the delay, Tap 4 as a new
MultiTap starts, and Feedback says how much, up to 90% so it never runs away:
from the last tap the whole figure repeats, quieter each time, and from an
earlier tap the figure overlaps itself in a new rhythm. A tap switched off
sends nothing back. Tone darkens each repeat, from 500 Hz to 18 kHz, and Low
cut thins each one, from 20 Hz to 2 kHz, 80 Hz as a new MultiTap starts, so
the repeats of a bass or a kick do not pile up into a rumble.

Mode chooses the kind of delay: Digital, clean and exact, as a new MultiTap
starts, or Analog, a model of the bucket-brigade chips of old analog echoes.
In Analog the four taps sit along one chain of stages moved by one clock, so a
change of tempo slides every echo together and bends its pitch on the way, and
Time change is not shown. Choosing Analog starts the delay on a warm dotted
echo: taps on 1/8d at 80%, 1/4 switched off, 1/4d at 55% and 1/2 at 35%, fed
back from Tap 3 at 40%, Tone at 3.5 kHz and Low cut at 120 Hz. Five gauges,
each from 0% to 100%, shape the device. Darkness takes stages away, so the
clock runs slower for the same time and the echoes grow darker and grainier,
35% as it starts. Noise is the hiss inside the device, which rises and falls
with the sound, as the device's compander makes it breathe, 15%. Drive
saturates each stage warmly, 30%. Wow is a slow drift of the clock and Flutter
a fast small wobble, each bending the echoes' pitch, 10% and 5%; at 100% both
are a seasick warble.

Mix sets how loud the echoes come in under the sound, which itself stays
whole, 35% as a new MultiTap starts. The delay holds up to four seconds, a bar
at 60 beats a minute.

## Reverb 1

Reverb 1 makes halls, rooms and plates of small delays whose lengths wander,
at a low sample rate and in few bits, so its tail is dark and a little grainy.
It makes the instrument stereo.

| Setting | What it does |
| --- | --- |
| Program | Small hall, Vocal plate, Large hall, Chamber, Percussion plate, Small hall 2, Room, Constant plate, or Chorus, which plays the sound through moving delays with no tail. |
| Bass, Mid | How long the sound below and above Crossover takes to die away. |
| Crossover | Where Bass ends and Mid begins. |
| Treble decay | The highs above it die away sooner. |
| Depth | From near to far. In Chorus, how far the delays move. |
| Pre-delay | How long the reverb waits. |
| Diffusion | From separate echoes to a smooth start. |
| Mode enhance | Moves the tail's delays, so that no tone rings on. |
| Decay optim. | Spreads the tail less as the sound grows quiet. |

## Reverb 2

Reverb 2 puts the sound in a room or on a plate, dense and smooth from its
first moment. It makes the instrument stereo. Decay is how long a sound takes
to die away, and Pre-delay how long the reverb waits.

| Program | What it is |
| --- | --- |
| Stereo room | A large hall that keeps the left and right apart. Position moves from the front, where the early reflections are loudest, to the back. Diffusion goes from separate reflections to smooth. Low factor and High factor make the lows under Low rolloff and the highs over High rolloff last longer or shorter than the middle. |
| Room | A plain room, with a Position of its own. |
| Plate | A bright plate. |
| Dense plate | A bigger, heavier plate. |

## Rotary

Rotary is a speaker cabinet whose horn and drum turn, heard by two
microphones. It makes the instrument stereo. The pitch, the level and the
brightness of each rotor change as it comes round, and each takes its own time
to change speed.

| Setting | What it does |
| --- | --- |
| Speed | Stop, Slow or Fast. A [Mod Matrix](MOD_MATRIX.md) route to the block's Speed adds its amount to the gauge, where Stop is 0%, Slow 50% and Fast 100%, and the sum is cut into three equal parts. |
| Volume | The cabinet's amplifier, which overdrives as it is turned up. |
| Distance | How far the microphones are. |
| Width | How far apart the microphones are. |
| Balance | More drum below 0, more horn above. |

## Tape

Tape is a reel-to-reel machine: its saturation, its bump in the bass and its
top.

| Setting | What it does |
| --- | --- |
| Drive | How hard the tape is hit. The loudness stays about the same. |
| Speed | 7.5 IPS is dark and thick, 15 IPS warm, and 30 IPS open and tight. The bump is at about 34, 56 or 98 Hz. |
| Bump | How much of the machine's bump is heard, up to about 6 dB, with a dip on each side of it. |

A second column, SERVICE, holds what wears and wavers. Each is off at 0.

| Setting | What it does |
| --- | --- |
| Wow, Flutter | The movement of [Wow & Flutter](#wow-flutter)'s studio reel. |
| Asperity | A faint noise that rises and falls with the sound. |
| Hiss | A steady noise while the instrument sounds. |
| Wear | Dulls the top, and lets the level waver. |
| Dropouts | Moments when the tape leaves the head: quieter and duller. |

While Asperity or Hiss is above 0, each side has noise of its own, and the
instrument is stereo. Silence stays silent.

## Wow & Flutter

Wow & Flutter bends the pitch as an unsteady tape machine does.

| Setting | What it does |
| --- | --- |
| Machine | How fast each part of the machine turns. |
| Wow | The slow bend, up to 3%. |
| Flutter | The fast waver, up to 1%. |
| Uneven | How much each turn differs from the last. |
| Drift | A slow wander over several seconds. |
| Scrape | A fast, rough tremble of the tape against the head. |
| Catches | Moments when the tape sticks and slips free. |
| Stereo | Moves the two sides a little apart, which makes the instrument stereo. |
