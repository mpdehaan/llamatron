# Backend

llamatron's backend, in `src/backend/`, plays the built-in synths and
FluidSynth, and sends every MIDI event on time. This page explains how it
works and how to change it, for a reader who may know no Rust. [Building
llamatron](BUILDING_THE_BACKEND.md) says how to build it.

## Why It Stands Apart

A synthesizer must hand the sound card a new chunk of sound every few
milliseconds; a late chunk is heard as a click. Rust compiles to native code
with no pauses to tidy memory, so one voice costs a few microseconds a chunk.
The backend keeps to its own threads, so that drawing a page never makes a
note late, and is a library of its own, so that another program can drive it
too.

## How It Runs

llamatron runs the backend on threads of its own, each handed its messages
through a channel:

- **`send`**: the real-time sender, which sends every event on time through
  the MIDI ports, the built-in synths and FluidSynth (`sender/`,
  `daemon/sending.rs`).
- **`render`**: no sound card; it plays the WAV export's built-in tracks into
  a file, as fast as it can.

| Direction | Message | What it carries |
| --- | --- | --- |
| to the engine | `instrument` | An instrument's number and its sound, every setting of every part. |
| to the engine | `notes` | Notes, each a time, a kind (start, end, every note ending, a clip starting, or taking notes back), an instrument, a pitch and a velocity. |
| to the engine | `silence` | Stop every sound at once, as Ctrl+T does. |
| to the engine | `close` | End. |
| from the engine | `ready` | The sample rate and how long every note is held back. |
| from the engine | `failed` | Why the engine could not start. |
| from the engine | `load` | Twice a second: how busy the engine is, its voices, and any dropouts. |
| from the engine | `statistics` | As it closes: its timing over the whole run. |

Each message is a MessagePack array, a compact binary list, with its length
written before it in four bytes (`src/backend/src/protocol/`).

A note's time is a moment on the computer's own steady clock, which the
tracker and the engine both read (`audio/clock.rs`), so they agree on when a
note falls without converting anything.

## The Sender

The sender (`sender/`) sends each event at its moment. Each event arrives as a
small record: its seconds on the timeline, its play's tag (a scene and a
track), its port, and its MIDI bytes. On macOS each event is handed to its
port a tenth of a second ahead, stamped with its moment: CoreMIDI delivers a
MIDI port's event then, and the built-in synths and FluidSynth place theirs on
the exact sample. What is handed can be taken back: stopping a clip, stopping
everything, or an edit heard at once flushes the ports holding what is
dropped, hands back what they keep, and undoes what handing the dropped events
did to the notes counted as sounding, so that a stop silences exactly what has
sounded. Elsewhere each event is sent as its moment comes, the sender's thread
sleeping and then spinning up to it.

## Threads

The engine's work is shared among threads, so that the one that makes the
sound never waits.

- **The reader** reads the tracker's messages. It compiles each instrument,
  building its wavetables, and renders each drum hit the first time it is
  needed, then hands both to the audio thread.
- **The audio thread** is the sound card's own. Each time the card asks for a
  chunk, it takes what the reader handed over, places each note on its exact
  sample, plays every voice and mixes the result. It never allocates memory,
  never waits on a lock and never touches a file.
- **The housekeeper** frees what the audio thread has finished with, such as
  an instrument that has been replaced, so that the audio thread never frees
  memory either.
- **The helpers** work out a busy block's instruments beside the audio
  thread, one helper for each core the system reports but one. Each block
  they share, the audio thread hands out its busy instruments, wakes as many
  helpers as it has instruments to hand out, less one, works out instruments
  itself, and mixes them all in their order once the last is done, so the
  sound is the same on any number of cores. They share the work once the
  instruments take past a quarter of a block, and stop a second after they
  no longer do. A helper sleeps until it is woken; on a Mac it asks the
  system to run it as audio.

The reader, the sender and the audio thread pass things through lock-free
queues (`rtrb`), each with one thread filling it and the audio thread emptying
it: the reader's carries instruments, the sender's carries notes, so neither
waits on the other, and the audio thread takes the reader's first.

## Placing a Note on Its Sample

With each chunk the sound card says when its first sample will reach the
speakers. Every note is held back by the same delay, the card's own latency
and one chunk, so a note sent on time is never late. The audio thread counts
how many samples into the chunk the note's moment falls, and the note starts
on exactly that sample, whatever the chunk's size. MIDI sent to other devices
is held back by the same delay, so the two land together.

## The Code's Folders

| Folder | What it holds |
| --- | --- |
| `protocol/` | The messages, and reading the tracker's values with a default for anything left out. |
| `daemon/` | The two ways of running, sending and rendering, and the drum hits rendered as notes arrive. |
| `sender/` | The real-time sender, and on macOS its hand-off to CoreMIDI. |
| `audio/` | The sound card's stream and its callback, the clock, and WAV files. |
| `engine/` | Notes and MIDI scheduled at exact samples, the mix, and the safety guard. |
| `instrument/` | The patch that plays a built-in instrument's parts together. |
| `parts/` | The parts that live in one folder each, holding everything of a part: what its settings are, as the Instrument page shows them, beside its sound. Today the effects, in `parts/effects/`, and the parts of a voice, in `parts/synth/`: its oscillators, filters, envelopes, Amp, modulators and Mod Matrix, a folder each, the low-pass gate a folder of its own that the Filter and the Amp both offer, and the speeds an LFO and Asheville both run at in `speeds.rs`. |
| `registry.rs` | The registries, the one place each part is built from by its name. |
| `drums/` | MechaDrum's recipes. |
| `fluid/` | FluidSynth, loaded at run time. |
| `dsp/` | Filters' building blocks and a seeded random source, which every part shares. |

## The Voice

Every built-in instrument but the drum machine is a voice of swappable parts,
those the Instrument page shows.

| Part | File | What it does |
| --- | --- | --- |
| Oscillators | `parts/synth/oscillators/`, a folder each, and its `tables.rs` | The raw sound: Basic's band-limited waveforms, Asheville's three analog oscillators, the SID-style chip, the Pocket chip, the acid bass's saw or square. |
| Env1, Env2, Env3 | `parts/synth/envelopes/`, a folder each | Env1 shapes the loudness, Env2 the filter's sweep, Env3 whatever the Mod Matrix sends it to: ADSR, AR, ASR, the SID chip's ADSR, the vactrol, the acid gate and the chip's sixteen steps. |
| Mod 1 to Mod 4 | `parts/synth/modulators/`, a folder each | The LFOs and the Snail, movement for the Mod Matrix. |
| Filter | `parts/synth/filters/`, a folder each | The ladder, diode, OTA, multimode and Sallen-Key filters, or the low-pass gate. |
| Matrix | `parts/synth/matrix/`, a slot's description in `slot.rs` | Six routes from a source, such as an LFO or the velocity, to a destination, such as the cutoff. |
| FX1 to FX4 | `parts/effects/` | Bitcrush, Drive, Bax and MultiTap, a folder each. |

`instrument/patch.rs` puts the parts together into an instrument and plays its
notes one sample at a time. The filters are zero-delay-feedback models: each
sample, the filter's loop is solved exactly, so the cutoff can sweep as fast
as an envelope moves it without stepping or blowing up, and full resonance
rings when the sound excites it and always dies away.

The drum machine, MechaDrum (`drums/`), renders each hit whole when its note
first arrives, from its five knobs, and replays it. The acoustic tom is a
physical model of a struck drum head's modes, and the Karplus drum a plucked
string turned drum.

## FluidSynth

Where FluidSynth is installed, the engine plays it in the same audio callback
(`fluid/`). The tracker gives it the path of FluidSynth's library,
found beside the installed `fluidsynth` program, and the SoundFont; the engine
loads the library at run time, so building the engine never needs FluidSynth.
The MIDI for FluidSynth's instruments arrives timed like every note, and the
engine renders FluidSynth up to each message's sample before playing the
message, so that each lands within FluidSynth's own block of 64 samples. The
mix is stereo: the built-in instruments in the middle, FluidSynth's sounds
where General MIDI pans them, each channel through its own safety guard.

## Safety

`engine/safety.rs` keeps every protection of the built-in synths, which no
setting can turn off. An instrument that produces a number that is not finite,
or a level far past anything a patch makes, is silenced and reset. The whole
mix then passes a filter that removes what is too low or too high to hear, a
limiter that holds it under full scale, a slow guard against sound staying
very loud, a final soft clip, and a latch that fades everything out after
repeated faults until Ctrl+T.

## Never Left Behind

The engine ends when its channel closes, which happens when the tracker closes
it or the tracker itself ends, however it ends. A problem inside the audio
thread plays silence and is counted, never stopping the sound card's stream,
and a problem anywhere else is told to the tracker.

## Rendering a WAV File

The WAV export plays the built-in tracks offline: the tracker runs the
renderer on a thread of its own and sends the instruments and every note timed
from the song's start, and the engine plays them through the same voices and
safety guard into a file, as fast as it can.

## Changing the Backend

`.claude/rules/RUST.md` holds the rules the code follows. In short:

- `cargo fmt` lays out the code, and `cargo clippy` with every warning an
  error checks it; `make check` runs both, and the tests,
  whenever a file under `src/` changes.
- Nothing in the audio thread may allocate, lock or block.
- `unsafe` is used only where the engine calls the operating system, each with
  a comment saying why it is sound.
- Each module's tests sit at its end, in `mod tests`, and run with `make test`.
