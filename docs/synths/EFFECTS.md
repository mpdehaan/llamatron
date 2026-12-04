# Effects

The FX tab has four effects, applied in order to the whole instrument. Each
has a Mix, which sets how much of the effect is heard. All are empty by
default.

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

## Bax

Changes the bass and treble.

| Setting | What it does |
| --- | --- |
| Bass | Sounds under about 100 Hz, from -15 dB to +15 dB |
| Treble | Sounds over about 10 kHz, from -15 dB to +15 dB |

Both are 0 dB by default, and `Bksp` goes back to it.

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

A rotating speaker cabinet. It makes the instrument stereo.

| Setting | What it does |
| --- | --- |
| Speed | Stop, Slow or Fast. A [Mod Matrix](MOD_MATRIX.md) route can change it. |
| Volume | Overdrives as it is raised |
| Distance | How far away the microphones are |
| Width | How far apart the microphones are |
| Balance | More drum below 0, and more horn above |

## Tape

A reel-to-reel tape machine.

| Setting | What it does |
| --- | --- |
| Drive | How hard the tape is hit. Loudness stays about the same. |
| Speed | 7.5 IPS is dark and thick, 15 IPS is warm, and 30 IPS is open and tight |
| Bump | Boosts the machine's bass, by up to about 6 dB |

These are in the SERVICE column, and do nothing at 0:

| Setting | What it does |
| --- | --- |
| Wow, Flutter | Bends the pitch slowly or quickly |
| Asperity | A faint noise that follows the sound |
| Hiss | A steady noise while the instrument sounds |
| Wear | Dulls the top and wavers the level |
| Dropouts | Short moments that are quieter and duller |

Asperity and Hiss make the instrument stereo.

## Tube Distortion

One tube pushed until it breaks up. Loud passages change how it distorts, and
it recovers after them. Loudness stays about the same.

| Setting | What it does |
| --- | --- |
| Drive | How hard the tube is pushed |
| Range | Normal, Bright for more top and 10 dB more drive, or Hot for 28 dB more drive |
| Top cut | Takes out the sound over 7 kHz |

These are in the TUBE column:

| Setting | What it does |
| --- | --- |
| Mode | See below |
| Bias | From starved, which is thin and sputters, at 0%, to overfed, which is fat, at 100%. The default is 50%. |
| Sag | How far loud passages pull the tube down. At 0% they do not. The default is 50%. |

| Mode | What it is |
| --- | --- |
| Triode | Warm, with even harmonics. It is the default. |
| Pentode | Harder, with odd harmonics |
| Breakaway | Clean until it overloads. It then distorts suddenly, and louder notes become quieter. |
| Rectifier | Very distorted. With a low Bias, notes play an octave higher. |

## Tube Saturator

Transformers and tubes in a row, for a glossy, warm sheen without obvious
distortion. Loud passages are held down a little as they come in, which glues
a part together. Loudness stays about the same.

| Setting | What it does |
| --- | --- |
| Pentode | How hard the first tube is pushed, which adds odd harmonics |
| Triode | How hard the second tube is pushed, which adds even harmonics |
| Iron | How much the transformers thicken the bass and lift the very top |

Pushing Pentode and Triode harder also holds loud passages down more.
| Saturation | A switch and an amount. Mixes in a third tube, which is pushed harder. It is off by default. |
| Sat. tone | What the third tube is sent. Low is the bass, Flat is everything and High is the treble. |
| Alt tube | Uses a more aggressive third tube |
| Air | Gently lifts the sound from 10 kHz up |

Sat. tone and Alt tube are heard only when Saturation is on.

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
