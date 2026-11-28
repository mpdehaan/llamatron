# Why llamatron

llamatron is a tool for composing music, and a sequencer and synthesizer that
plays it on its own: through its built-in synths, MIDI devices or FluidSynth.
A song can be finished in a DAW, or never leave llamatron.

llamatron borrows from three places: Ableton Live, whose Session View shapes
how a song is laid out; the Sequentix Cirklon, whose step sequencing shapes
how patterns are written; and the Elektron Monomachine, whose arpeggiator and
parameter locks shape how a few notes become a line. This page says what was
taken from each, where llamatron differs, and why. From there llamatron goes
its own way, above all in its generators and in how chains of generators
reshape a song.

## Composing at the Scale of a Song

A DAW is good at finishing music: instruments, effects, automation, mixing. It
is not the cheapest place to try a structural idea. Changing a song's key,
swapping the bass line under every section, or trying another play order for a
riff means editing many clips by hand.

llamatron composes at the scale of a whole song, precise enough to change one
note and broad enough to recast whole sections at once. Its notes aren't tied
to a clip: patterns are shared between clips, and the rest of its design
begins there.

The structure is saved in a YAML file: the patterns, scales, tracks, scenes
and the settings that tie them together. The file holds a set of songs, as a
band plays a set: the set shares the patterns, scales, generators, chains and
grooves, and each song has its own tracks and scenes.

llamatron plays a set in real time, on its built-in synths, over MIDI or
through FluidSynth, and exports a song as a Live set or MIDI files in seconds.
A song's shape can be worked out here, with room to try things, then taken to
Live for mixing and automation; or it can stay here to the end, played on the
built-in synths, performed live, recorded as a video, or exported as a WAV
file.

## Shared Patterns

In Live, a clip owns its notes. A riff on three tracks, or in five scenes, is
three or five copies, and a change to it is made in each.

In llamatron a pattern is written once and clips refer to it by name; change
the pattern and every clip that plays it follows. The same rule holds
throughout: clips name patterns, chains and tracks; chains name generators;
the song, its scenes and its clips name scales; tracks name instruments.
Renaming anything updates everything that refers to it, so names are safe to
change.

## Degrees and Scales

A pattern holds scale degrees, not pitches, and a degree becomes a note as
late as possible, when the clip that plays it knows its scale. The song
chooses a scale, and any scene or clip can choose another, so a key change is
one edit, and a modulation for one section is one edit to that scene.

A chord written as a number, such as `7`, stacks scale notes above the degree,
so it stays in the scale and changes with it: a seventh on the second degree
of a major scale is minor, and on the fifth dominant. Named chord symbols,
such as `dom7` or `m7b5`, are exact intervals for a chord that should leave
the scale. The two are kept apart so that a bare number always means a chord
of the scale.

Scales are named objects of the set, with any name. A song whose scenes all
use a scale called `main` moves to a new key when `main` is changed.

The cost is that writing in llamatron means thinking in scales. Drum
patterns, which use note letters, and fixed chord symbols are the ways around
it.

## Generators and Chains

A pattern says what a part is; a generator says how it is played. A generator
changes the notes a clip has made, working on the finished clip rather than
the pattern, so nothing written changes: the pattern stays, other clips that
play it are untouched, and the generator follows whatever scale, chord or
tempo the clip is in.

Generators are kept in chains, lists that run one after another, each working
on what the last made. A clip names the chains it runs, and so can a scene and
a track: a clip runs its own, then its scene's, then its track's, so one chain
on a track shapes every clip the track plays, and one on a scene a whole
section.

A generator is like paint. A chain applies it to exactly the clips that should
have it, and editing the generator changes everything painted with it, across
every song of the set. Where a setting such as a strum or a density can also
be made on one clip, scene or track, the generator still serves the clips
across a song that should share one shape.

The kinds, listed together on the Generators page:

- **Arpeggiators**, which turn chords into lines, and **Ratchets**, a
  pattern's row that turns a step into quick repeats (see the Cirklon,
  below).
- **Chords**, which move a figure written over one chord through a chord
  progression, voicing each chord nearest the one before.
- **Guitarify**, which strums a chord's notes in time like a guitarist's hand.
- **Shapes**, Density, Swell and Articulate, which shape how many notes play,
  how loud and how long, ramping across a clip or a section, for builds,
  crescendos and fades.
- **Timing**, rows of steps that slide notes into the next, shorten them, or
  push them early and late, each on its own cycle against the pattern.
- **Phrasing**, which delivers a tune in lines, with a breath, a rise and a
  fall.
- **Musician**, which plays a part as a player of the band would.
- **Drifts**, one slow process for the whole song that moves velocity,
  probability, degrees, the scale or the root from one version to another.
- **Hockets**, which deal one track's notes out among other tracks in turn,
  one note each, so a melody passes between voices.

Each generator says when it starts over: with every clip, the first time each
scene plays, or never, carrying on from the song's top, so a progression or
an arpeggio can run across scenes.

## Cirklon Influences

The pattern editor is a Cirklon-style step grid: a row per property, a column
per step, with rows for degree, gate, velocity, probability, ratchet, glide,
tie and the rest, in sections that open and close so a long list stays
readable. Tab switches to a piano roll of the same pattern. From the Cirklon
also come:

- Play directions, by the Cirklon's names: forward, reverse, alternate,
  pendulum, random, brownian and others, a pattern's length unchanged
  whichever order its steps play in.
- Note grab, where a step takes the note another track most recently played.
- Ratchets, which split a step into equal repeats, and ratchet offsets, which
  move each repeat along the scale.
- CC rows, like the Cirklon's aux rows, each assigned a CC number per track,
  so one pattern can move different controls on different tracks.
- Ties, which hold a note across the steps that follow it.
- A text interface quick to move around in: the Cirklon's screens put much
  information in a small space and reach any of it in a few presses, and
  llamatron's pages do the same.

The Cirklon's accumulators inspired llamatron's draws, eight short lists of
numbers the whole song shares, from which any step can take the next number to
move a note along the scale or change a velocity. Unlike accumulators, they
are song-wide rather than per pattern, dealt from a list rather than counted,
in any play direction or as a serial row that uses every value once before any
comes again, and kept from scene to scene unless a scene resets them. A step
can also stop its clip, start its pattern over or stay silent when a
condition about a draw holds.

The Cirklon arranges patterns in a song mode; llamatron arranges them on the
Arrange page's grid of scenes and tracks, from Live (see Text Interface,
below).

## Monomachine Influences

The arpeggiator takes its design from the Monomachine's. Besides playing a
chord's notes in order, it has an octave range, a choice of when to jump
octaves, and a row of up to sixteen offset steps, each moving its note along
the scale, silent steps allowed. With offsets, one held note or chord becomes
a line of its own, so lead parts can be written from very little.

Slide on a CC row ramps a value to the next one, as the Monomachine's
parameter slide does. The CC rows can be used as Elektron parameter locks are,
a value set on a step changing a parameter as that step plays, except that a
value in llamatron holds until the next is set, where a parameter lock applies
to its step alone. The CC rows are also the Cirklon's aux rows, and the two
influences meet there.

## Controlled Chance

llamatron has many more ways to add randomness than a DAW's clip editor:
probability per step, random and brownian play directions, random arpeggiator
orders, drifts that wander between two versions of a part, draws dealt in a
random order, and chains that stack all of these on a clip. Every play and
every export is a new take. While a song plays in real time, one take is kept
for the whole play, so an edit changes only what was edited.

Randomness never changes a length. A note that probability drops becomes a
rest of the same length, and a random direction plays the same number of
steps, so the arrangement stays as written while the notes vary.

## Live Play

A song can be played in real time while it is written: on the
[built-in synths](SYNTHS.md), through MIDI to hardware or software synths, or
through FluidSynth, a software synthesizer llamatron starts itself, so someone
with no synthesizer and no DAW hears every example at once. Each track chooses
an instrument, a built-in synth, a MIDI device and channel, or FluidSynth, and
every example plays as it comes.

Playing follows Live's Session View. Space on a scene launches it, and when it
is done each clip's follow action starts the clip below, so a song plays top
to bottom as the export lays it out. A clip can be launched on its own, and
every launch made by hand waits for the next bar, as Live's quantization
does. Looping clips play on until the scene below starts on their track.

The song keeps playing during editing, on any page, and every edit is heard: a
note in a pattern, a scale, a tempo, a clip made to loop, a track muted. Each
song says when an edit is heard: at the next bar, at each clip's next pass, or
at once. So a set can be performed: loop a scene, make a new scale, assign it,
and hear the music change.

While a song plays, Arrange can show a visualizer over its clips, and a take
can be recorded as a video, played from the top by itself or performed by
hand until stopped. None of this changes an export, which always plays the
song as written, once through.

## Timing and Performance

A sequencer is only as good as its timing, and llamatron treats every
millisecond as part of a budget: the margin that keeps time steady while the
computer does other work. The song is played into its notes before they are
due, so nothing is worked out when a note should sound, and everything that
plays runs in Rust, apart from the pages the tracker draws, on threads of its
own that never wait for the screen.

The sequencer and the synths are one. The built-in synths are not a separate
program that MIDI is sent to and hoped to arrive on time: they live in the
same backend as the sender, and every note reaches them stamped with its
moment. The sound card says when each chunk of sound will reach the speakers,
and each note starts on exactly its sample, whatever the chunk's size. MIDI to
other devices is held back by the same delay, and on macOS is handed ahead to
CoreMIDI stamped with its moment, so the built-in synths, FluidSynth and
outboard gear land together.

This also makes llamatron an instrument to perform with. Every change made
while the song plays is heard: a note, a scale, a synth's filter, a
generator, a tempo. A launch by hand waits for the next bar, so a performance
stays in time, and a take can be recorded as it happens. The protections of
the [built-in synths](SYNTHS.md#how-the-sound-is-made) and `Ctrl+T`, which
silences everything, keep ears and speakers safe.

## Text Interface

The interface is a tracker's in spirit, a grid of steps edited from the
keyboard, but meant to be found by looking rather than learned. Every key that
works on a screen is shown there or in its F1 help, so there are no shortcuts
to remember, and the same few keys do the same things everywhere: ESC goes
back, F1 explains the page, ENTER chooses, and Space plays, stops and toggles.

Live's influence is clearest on the Arrange page. Scenes are rows and tracks
columns, as in Session View, so the whole song shows as one grid rather than a
list of pattern changes. Hardware sequencers tend to arrange a song as a
sequence of pattern changes; the grid shows the structure at a glance.

## Other DAWs

The Live set is the only export that makes a complete project. Other DAWs are
supported through MIDI: one file for the whole song, a file per track, or a
file per clip, the scenes laid end to end so every file lines up when dragged
in, and a General MIDI file that any General MIDI player plays with a sound
chosen for each track. With no DAW, a song plays on the built-in synths,
through FluidSynth or MIDI devices, and can be exported as a WAV file.

## Non-Goals

llamatron is not an audio editor or a mixer: it records and edits no audio,
and has no mixing desk or automation lanes. Its own sound comes from its
built-in synths, and a song can be released straight from a WAV export. The
Live set it makes is deliberately bare, notes, tempo and CC envelopes, with no
instruments, effects, panning or automation, for songs better finished with a
DAW's mixing and effects.
