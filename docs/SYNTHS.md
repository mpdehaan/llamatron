# Synths

llamatron's built-in synths play a set with no DAW, no hardware and no
SoundFont. A built-in instrument is a semi-modular synth drawing on
monosynths, grooveboxes and eurorack modules: its parts come wired as a player
expects; its engines, chip voices, an acid bass and a drum machine among them,
each start as a finished sound; and every part can be replaced by another, so
an acid bass's oscillator can play through a vactrol and a low-pass gate, and
a chip voice through a ladder filter.

## Choosing a Synth

On the Instruments page, open an instrument and set the Engine field on its
Engine tab to LlamaSynth. The tabs after it then hold the synth's parts, and
the Oscillators tab's Type chooses which engine's oscillator it plays.

![The instrument page, the cursor on the Engine field](screenshots/synth_engine_field.svg)

An engine is a starting point, a preset of every part: choosing one fills the
Oscillators, Envelopes, Filter, Modulators, FX and Mod Matrix tabs as that
synth has them. Each part has a Type, and any part can then be swapped for
another type, even one another engine starts with. A part's settings are only
the ones its type has, so an ADSR shows its Attack, Decay, Sustain and
Release, and a vactrol its Cell, Memory, Age and Stability.

## Engines

The engines come in two lists. A standard engine plays notes, for a lead, a
bass, a pad or a chord. A drum engine plays hits, for a percussion instrument,
each note tuning the drum. Engines marked planned are agreed and not built
yet; their pages say so.

### Standard

- Basic: [Basic](synths/engines/BASIC.md).
- Analog Mono: [Oh3](synths/engines/OH3.md),
  [Asheville](synths/engines/ASHEVILLE.md),
  [Monorail](synths/engines/MONORAIL.md) (planned).
- Analog Poly: [Choir](synths/engines/CHOIR.md) (planned),
  [MozaicClassic](synths/engines/MOZAICCLASSIC.md) (planned),
  [MozaicHypersaw](synths/engines/MOZAICHYPERSAW.md) (planned),
  [Syrup](synths/engines/SYRUP.md) (planned).
- Chip: [SID](synths/engines/SID.md), [Pocket](synths/engines/POCKET.md),
  [DustCart](synths/engines/DUSTCART.md) (planned),
  [BitArcade](synths/engines/BITARCADE.md) (planned),
  [Bytecrunch](synths/engines/BYTECRUNCH.md) (planned).
- Classic Keys: [Piano](synths/engines/PIANO.md) (planned),
  [Tonewheel](synths/engines/TONEWHEEL.md) (planned), [Combo
  Organ](synths/engines/COMBO_ORGAN.md) (planned),
  [Stringy](synths/engines/STRINGY.md) (planned).
- Digital: [FM](synths/engines/FM.md) (planned).
- Noise and Glitch: [Bit Saw](synths/engines/BIT_SAW.md) (planned),
  [PhoneHome](synths/engines/PHONEHOME.md) (planned),
  [Dialup](synths/engines/DIALUP.md) (planned).
- Other Modeling: [Pluck](synths/engines/PLUCK.md) (planned),
  [Strings](synths/engines/STRINGS.md) (planned),
  [Pipe](synths/engines/PIPE.md) (planned).
- Wavetable: [Wavetable](synths/engines/WAVETABLE.md) (planned).
- West Coast: [ComplexOsc](synths/engines/COMPLEXOSC.md) (planned),
  [Harm](synths/engines/HARM.md) (planned).

### Drum

- Classic: [MechaDrum](synths/engines/MECHADRUM.md),
  [Oh8](synths/engines/OH8.md) (planned), [Oh9](synths/engines/OH9.md)
  (planned), [SynTom](synths/engines/SYNTOM.md) (planned).
- FM Drums: [FM](synths/engines/FM_DRUMS.md) (planned).
- Noise: [Glitch Drum](synths/engines/GLITCH_DRUM.md) (planned),
  [Chirpy](synths/engines/CHIRPY.md) (planned), [Pocket
  Drum](synths/engines/POCKET_DRUM.md) (planned).
- Modeling: [Struck](synths/engines/STRUCK.md) (planned).

## How a Voice Is Wired

Each note is a voice, run one sample at a time. Its oscillator makes the tone,
its pitch moved by the glide and by the Mod Matrix. The filter takes part of
the tone away, its cutoff moved by Env 2 through the filter's Env amount, by
key tracking and by the Mod Matrix. The amp sets the loudness, from Env 1 and
the note's velocity, moved by the Mod Matrix. These routes are wired in, as a
semi-modular synth's normalled connections are, so every slot of the Mod
Matrix stays free. The instrument's voices are then added together and pass
through its effects in order.

A shared filter is the exception to "each note its own": the voices are added
first, and the one filter, moved by the newest note, takes their sum. A
low-pass gate is always each note's own, since it is that note's amp as well
as its filter.

Each part has a page of its own:

| Tab | Page |
| --- | --- |
| Oscillators, the raw tone and the Voice settings | [Oscillators](synths/OSCILLATORS.md) |
| Env 1, Env 2 and Env 3 | [Envelopes](synths/ENVELOPES.md) |
| Four modulators, each an LFO or a Snail | [LFOs](synths/LFOS.md) |
| The filter or the low-pass gate | [Filters](synths/FILTERS.md) |
| The Amp each note ends in | [Amp](synths/AMP.md) |
| Four effects in order, the FX tab | [Effects](synths/EFFECTS.md) |
| Six routes of what moves what | [Mod Matrix](synths/MOD_MATRIX.md) |

A setting shown as a bar is a gauge: `[` and `]` step it, by more as a time or
a frequency grows, and `ENTER` types it.

## How the Sound Is Made

The synths run in llamatron's backend on threads of their own, so drawing a
page never makes a note late ([Backend](BACKEND.md)). The sound reaches the
sound card through cpal, a Rust library for audio output: CoreAudio on macOS,
ALSA on Linux and WASAPI on Windows. llamatron is built and played mostly on
macOS, so a problem with sound on Linux or Windows is most likely in the sound
card's driver or cpal's support for it. While a song plays, how busy the
synths are and any dropouts show beside the clock ([Playback
Lights](PLAYING_LIVE.md#playback-lights)).

The audio callback, which the sound card calls for each chunk, only plays:
everything an instrument needs is made when the instrument is compiled, on
another thread, and the callback allocates nothing and waits on no lock. Notes
and changes reach it through lock-free queues. MIDI and FluidSynth are held
back by the moment the sound takes to reach the speakers, so every instrument
lands together.

Whatever a patch does, the built-in sound protects ears and speakers: a part
that runs away is silenced and starts again clean, the lowest rumble and the
highest hash are taken out, and a limiter keeps the loudest peaks just under
full scale; `Ctrl+T` silences everything.
