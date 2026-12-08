# Backend

llamatron's backend, in `src/backend/`, plays the built-in synths and
FluidSynth, and sends every MIDI event on time. This page explains how it works
and how to change it. It assumes no knowledge of Rust. To build it, see
[Building llamatron](BUILDING_THE_BACKEND.md).

A synthesizer must give the sound card a new chunk of sound every few
milliseconds. A late chunk is heard as a click. The backend has its own
threads, so drawing a page never delays a note.

## How It Runs

llamatron starts the backend in one of two ways, and sends it messages through
a channel:

- **`send`** plays in real time, through MIDI ports, the built-in synths and
  FluidSynth (`sender/`, `daemon/sending.rs`).
- **`render`** plays a WAV export's built-in tracks into a file, as fast as
  possible, with no sound card.

| Direction | Message | What it carries |
| --- | --- | --- |
| to the engine | `instrument` | An instrument's number and every setting of its sound |
| to the engine | `notes` | Notes, each with a time, a kind, an instrument, a pitch and a velocity. The kinds are start, end, every note ending, a clip starting, and taking notes back. |
| to the engine | `silence` | Stop every sound at once, as `Ctrl+T` does |
| to the engine | `close` | End |
| from the engine | `ready` | The sample rate, and how long every note is delayed |
| from the engine | `failed` | Why the engine could not start |
| from the engine | `load` | Twice a second, how busy the engine is, its voices and any dropouts |
| from the engine | `statistics` | As it closes, its timing over the whole run |

Each message is a MessagePack array, which is a compact binary list. Its length
is written before it in four bytes (`src/backend/src/protocol/`).

A note's time is read from the computer's steady clock, which the tracker and
the engine share (`audio/clock.rs`).

## The Sender

The sender (`sender/`) sends each event at its moment. An event has its time,
its play's tag (a scene and a track), its port and its MIDI bytes.

On macOS, each event is given to its port a tenth of a second early, stamped
with its time. CoreMIDI then delivers it on time. The built-in synths and
FluidSynth place theirs on the exact sample.

Events that were sent early can be taken back. Stopping a clip, stopping
everything or editing a playing clip flushes the ports that have dropped
events. The sender then sends the remaining events again, and corrects its
count of sounding notes, so that a stop ends exactly the notes that sounded.

On other systems, the sender's thread sleeps until shortly before each event,
then spins until its time.

## Threads

- **The reader** reads the tracker's messages. It compiles each instrument and
  builds its wavetables. It also renders each drum hit the first time it is
  needed. It then passes both to the audio thread.
- **The audio thread** belongs to the sound card. For each chunk, it places
  each note on its sample, plays every voice and mixes the result. It never
  allocates memory, waits on a lock or touches a file.
- **The housekeeper** frees the memory that the audio thread has finished
  with, such as a replaced instrument.
- **The helpers** calculate a busy block's instruments beside the audio
  thread. There is one helper for each core the system reports but one. They
  start when the instruments take more than a quarter of a block, and stop a
  second after they no longer do. The audio thread mixes the instruments in
  the same order on any number of cores, so the sound is the same. On a Mac,
  the system runs the helpers as audio threads.

The reader and the sender pass things to the audio thread through lock-free
queues (`rtrb`), one each. The audio thread empties the reader's first.

## Placing a Note on Its Sample

With each chunk, the sound card says when its first sample will reach the
speakers. Every note is delayed by the card's own latency and one chunk, so a
note sent on time is never late. The audio thread starts the note on the sample
where its time falls. MIDI to other devices has the same delay, so both are
heard together.

## The Code's Folders

| Folder | What it contains |
| --- | --- |
| `protocol/` | The messages, and reading the tracker's values with a default for anything left out |
| `daemon/` | The two ways of running, and the drum hits rendered as notes arrive |
| `sender/` | The real-time sender, and on macOS its use of CoreMIDI |
| `audio/` | The sound card's stream and callback, the clock, and WAV files |
| `engine/` | Notes and MIDI at exact samples, the mix, and the safety guard |
| `instrument/` | The patch that plays an instrument's parts together |
| `parts/` | Each part in a folder, with its settings, texts and sound. Effects are in `parts/effects/`, and the parts of a voice are in `parts/synth/`. |
| `registry.rs` | The registries, the one place each part is built from by its name |
| `drums/` | MechaDrum's drums |
| `fluid/` | FluidSynth, loaded at run time |
| `dsp/` | Filter building blocks and a seeded random source, which every part shares |

## The Voice

| Part | Files |
| --- | --- |
| Oscillators | `parts/synth/oscillators/`, a folder each, and `tables.rs` |
| Env 1 to Env 3 | `parts/synth/envelopes/`, a folder each |
| Mod 1 to Mod 4 | `parts/synth/modulators/`, a folder each |
| Filter | `parts/synth/filters/`, a folder each |
| Low-pass gate | `parts/synth/low_pass_gate/`, used by the Filter and the Amp |
| Mod Matrix | `parts/synth/matrix/`, with a slot's description in `slot.rs` |
| FX 1 to FX 4 | `parts/effects/`, a folder each |

`instrument/patch/` joins the parts into an instrument and plays its notes one
sample at a time. The filters solve their feedback loop exactly for each
sample, so a fast cutoff sweep does not step or become unstable.

MechaDrum (`drums/`) renders each hit when its note first arrives, and replays
it after that.

## FluidSynth

If FluidSynth is installed, the engine plays it in the same audio callback
(`fluid/`). The tracker gives the engine the path of FluidSynth's library and
of the SoundFont. The engine loads the library at run time, so building the
engine does not need FluidSynth.

The engine renders FluidSynth up to each message's sample before playing the
message. Each message lands within FluidSynth's own block of 64 samples.

## Safety

`engine/safety.rs` has the protections of the built-in synths. No setting can
turn them off. An instrument that produces a number that is not finite, or a
level far beyond what a patch makes, is silenced and reset. The whole mix then
passes through these:

1. A filter removes what is too low or too high to hear.
2. A limiter stays under full scale.
3. A slow guard turns down sound that stays very loud.
4. A final soft clip.
5. A latch fades everything out after repeated faults, until `Ctrl+T`.

The engine ends when its channel closes, which happens when the tracker ends
for any reason. A problem inside the audio thread plays silence and is counted.
Any other problem is reported to the tracker.

## Rendering a WAV File

For a WAV export, the tracker runs the renderer on its own thread. It sends the
instruments and every note, timed from the song's start. The engine plays them
through the same voices and safety guard into a file.

## Changing the Backend

`.claude/rules/RUST.md` has the rules the code follows. In short:

- `make -f Makefile.dev check` formats the code, lints it with every warning an error, and
  runs the tests.
- Nothing in the audio thread may allocate, lock or block.
- `unsafe` is used only where the engine calls the operating system or
  FluidSynth's library. Each use has a comment that says why it is sound.
- Each module's tests are at its end, in `mod tests`. Run them with
  `make -f Makefile.dev test`.
