# Effects

The FX tab has two effects, applied in order to the whole instrument. Most
have a Mix, which sets how much of the effect is heard. Both are empty by
default. Each also has Bypass, at the foot of its box. When Bypass is on, the
sound passes through to the next effect unchanged. It is off by default. The
[mixers](../MIXERS.md) and FluidSynth instruments have the same effects and
Bypass.

![The FX tab](../screenshots/synth_effects.svg)

## Drive

Distorts the sound.

| Setting | What it does |
| --- | --- |
| Curve | Soft and Warm saturate. Hard clips. Fold and Wrap are harsh and digital. |
| Amount | How much. At 0 the sound does not change. Loudness stays about the same. |

## Bitcrush

Makes a sound lo-fi.

| Setting | What it does |
| --- | --- |
| Rate | Lowers the sample rate, so high notes become metallic |
| Bits | Uses fewer bits, for a gritty hiss |
| Dither | Adds a soft hiss, so that quiet sounds fade smoothly. It is off by default. |

## Cut Filter

Takes away rumble under the music and treble over it, with no color of its
own. By default the LOW CUT is at 20 Hz and the HIGH CUT at 20 kHz, so only
what lies outside hearing goes.

| Setting | What it does |
| --- | --- |
| LOW CUT Freq | Off, 20, 30, 40, 60, 80 or 120 Hz. Sounds under it are taken away. |
| LOW CUT Slope | 12 dB or 24 dB an octave. It is 24 dB by default. |
| HIGH CUT Freq | Off, 10, 12, 14, 16, 18 or 20 kHz. Sounds over it are taken away. |
| HIGH CUT Slope | 12 dB or 24 dB an octave. It is 12 dB by default. |

A low cut of 60 Hz or more thins a sound, which suits pads, leads and chords
that should stay out of the bass's way. On a bass or a kick it takes away the
body.

## Tilt EQ

Tips the whole sound around a center, the Pivot. Turned up, it lifts the
treble and lowers the bass by the same amount, so the sound gets brighter.
Turned down, it gets darker and fuller.

| Setting | What it does |
| --- | --- |
| Tilt | From -6 dB to +6 dB in half decibels. It is 0 dB by default, and `Bksp` goes back to it. |
| Pivot | 250 Hz, 500 Hz, 1 kHz or 2 kHz, the frequency that stays as it is. It is 1 kHz by default. |

## Shelf EQ

Lifts or cuts the bass and the treble, each from a frequency of its own. By
default it is the classic hi-fi tone control, at 100 Hz and 10 kHz.

| Setting | What it does |
| --- | --- |
| LOW SHELF Freq | 50, 80, 100, 150, 200 or 300 Hz. It is 100 Hz by default. |
| HIGH SHELF Freq | 3, 5, 8, 10, 12 or 16 kHz. It is 10 kHz by default. |
| Gain | From -15 dB to +15 dB in half decibels. It is 0 dB by default, and `Bksp` goes back to it. |
| Slope | 6 dB, the tone control's gentle curve, or 12 dB, a firmer shelf. It is 6 dB by default. |

The Cut Filter, the Tilt EQ and the Shelf EQ have no Mix. A
[Mod Matrix](MOD_MATRIX.md)
route can move the Tilt EQ's Tilt and Pivot, and the Shelf EQ's Gains and
Freqs, smoothly. A moved Freq or Pivot sweeps between its steps.

## Program EQ

A passive program equalizer, for broad and musical tone shaping of a bass,
a drum mixer or a whole mix. Its knobs run from 0% to 100%. By default
every Boost and Atten is 0, so the sound does not change. A make-up stage
after the equalizer adds a gentle color. Boosting makes the sound louder, and
cutting makes it quieter.

The LOW column shapes the bass:

| Setting | What it does |
| --- | --- |
| Freq | 20, 30, 45, 60, 80, 100 or 150 Hz. It is 60 Hz by default. |
| Boost | Lifts the bass under Freq, by up to about 16 dB |
| Atten | Cuts the bass under Freq, by up to about 20 dB |

Boost and Atten work at once. Turned up together, they lift the deep bass and
dip the sound just above it, a classic way to add weight without mud.

The HIGH column shapes the treble:

| Setting | What it does |
| --- | --- |
| Freq | From 2 kHz to 20 kHz, where Boost peaks. It is 8 kHz by default. |
| Boost | Lifts a band around Freq, by up to about 13 dB |
| Bandwidth | How wide the boost is, from sharp at 0% to broad at 100%. It is 50% by default. |
| Atten | Cuts the treble over Shelf |
| Shelf | 5, 7.5, 10, 15 or 20 kHz, where Atten starts. It is 20 kHz by default. |

Boosting at one frequency and cutting from a higher Shelf adds air without
harshness. A [Mod Matrix](MOD_MATRIX.md) route can move every knob and
frequency smoothly. A moved frequency sweeps between its steps.

## MultiTap

A delay with four echoes, or taps, each with its own time and level. By
default they are on 1/8, 1/4, 1/4d and 1/2.

| Setting | What it does |
| --- | --- |
| Sync | Sets tap times in beats, from 1/32 to 1/1, dotted (`d`) or triplet (`t`). It is on by default. When it is off, times are from 1 to 4000 ms. |
| Tap 1 to Tap 4 | A switch, a time and a level. Left and Right move between them, and `Space` or `ENTER` turns the switch. |
| Time change | What happens when a time changes. Fade crossfades, and is the default. Glide bends the pitch. |
| Feedback from | Which tap is repeated. By default it is Tap 4. |
| Feedback | How much is repeated, up to 90% |
| Tone | Darkens each repeat, from 500 Hz to 18 kHz |
| Low cut | Thins each repeat, from 20 Hz to 2 kHz. The default is 80 Hz. |
| Mode | Digital is clean, and is the default. Analog is like an old bucket-brigade echo, and sets its own starting sound. |
| Mix | How loud the echoes are. The default is 35%. |

Analog adds these, each from 0% to 100%:

| Setting | What it does | Default |
| --- | --- | --- |
| Darkness | Makes the echoes darker and grainier | 35% |
| Noise | Adds a hiss that follows the sound | 15% |
| Drive | Saturates | 30% |
| Wow | Bends the pitch slowly | 10% |
| Flutter | Bends the pitch quickly | 5% |

The longest delay is four seconds.

## Reverb 1

Halls, rooms and plates with a dark, slightly grainy tail. It makes the
instrument stereo.

| Setting | What it does |
| --- | --- |
| Program | Small hall, Vocal plate, Large hall, Chamber, Percussion plate, Small hall 2, Room, Constant plate, or Chorus, which has no tail |
| Bass, Mid | How long sound below and above Crossover lasts |
| Crossover | Where Bass ends and Mid begins |
| Treble decay | Highs above it die away sooner |
| Depth | From near to far. With Chorus, how much it moves. |
| Pre-delay | How long the reverb waits |
| Diffusion | From separate echoes to smooth |
| Mode enhance | Moves the tail, so that no tone rings |
| Decay optim. | Spreads the tail less as it gets quiet |

## Reverb 2

A dense, smooth room or plate. It makes the instrument stereo.

| Setting | What it does |
| --- | --- |
| Decay | How long it lasts |
| Pre-delay | How long the reverb waits |
| Program | See below |

| Program | What it is |
| --- | --- |
| Stereo room | A large hall that keeps left and right apart. Position moves from front to back, and Diffusion goes from separate reflections to smooth. Low factor and High factor change how long the lows under Low rolloff and the highs over High rolloff last. |
| Room | A plain room, with a Position |
| Plate | A bright plate |
| Dense plate | A bigger, heavier plate |

## Rotary

A rotating speaker cabinet, with a horn for the treble and a drum for the
bass. It makes the instrument stereo. The rotors speed up and slow down as
heavy machines do, the horn quickly and the drum slowly, and a stopped horn
comes to rest facing forward. Each instrument's cabinet turns a little
differently.

| Setting | What it does |
| --- | --- |
| Speed | Stop, Slow or Fast. A [Mod Matrix](MOD_MATRIX.md) route can change it. |
| Drum speed | "with horn", the default, follows Speed. "slow" keeps the drum slow while the horn changes, and "stopped" keeps it still. |
| Acceleration | How quickly the rotors change speed. By default it is 50%, the cabinet's own times. Higher is quicker, and lower is slower. |
| Drive | How hard the cabinet's amplifier is pushed. Loudness stays about the same. Near 0% it is clean. Pushed hard, chords growl, and a loud held chord sags a little and recovers. By default it is 20%. |
| Distance | How far away the microphones are. Near is dry and throbbing. Far hears more of the cabinet, and is wider and calmer. |
| Width | How far apart the microphones are |
| Balance | More drum below 0, and more horn above |

## Tape

A reel-to-reel tape machine.

| Setting | What it does |
| --- | --- |
| Drive | How hard the tape is hit. Loudness stays about the same. |
| Speed | 7.5 IPS is dark and thick, 15 IPS is warm, and 30 IPS is open and tight |
| Bump | Boosts the machine's bass, by up to about 6 dB |
| Stereo | Turns a mono sound stereo, as two tracks of one tape. It is off by default. |

These are in the SERVICE column, and do nothing at 0:

| Setting | What it does |
| --- | --- |
| Wow, Flutter | Bends the pitch slowly or quickly |
| Asperity | A faint noise that follows the sound |
| Hiss | A steady noise while the instrument sounds |
| Wear | Dulls the top and wavers the level |
| Dropouts | Short moments that are quieter and duller |

With Stereo on, each track has its own hiss, asperity and wear, and its own
small differences in saturation, treble and level, as two tracks of a real
machine have. Wow, flutter and dropouts are the tape's, so both tracks share
them.

On a sound that is already stereo, such as after a reverb or on a mixer,
Tape, Bitcrush, the Shelf EQ, the Program EQ and MultiTap's Analog mode play
each side with slightly different parts and noises of their own, as two
halves of a real stereo unit do. On a mono sound they play exactly as set.

## Wow & Flutter

Bends the pitch as an unsteady tape machine does.

| Setting | What it does |
| --- | --- |
| Machine | Which machine's movement to use |
| Wow | The slow bend, up to 3% |
| Flutter | The fast waver, up to 1% |
| Uneven | How much each turn differs |
| Drift | A slow wander over several seconds |
| Scrape | A fast, rough tremble |
| Catches | Moments when the tape sticks and slips |
| Stereo | Moves the two sides apart, which makes the instrument stereo |
