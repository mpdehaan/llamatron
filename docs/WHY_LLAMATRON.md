# Why llamatron

Digital audio workstations have existed for some time, but they all have their own personalities.

Generally, most don't have very good music theory support - if they do, it has been tacked on
later in their implementations.  They generally also do not understand the idea of reusing patterns.

Llamatron also has a somewhat unique randomness system, "draws", based on user-customizable decks
of cards that can influence notes and provide variety in repetitive patterns, without the need
to create endless pattern variations.

Whereas many DAWS have built-in synths and effects, these programs often contain too much, which
can be distracting, and some of the implementations may be done in a way that has a particular
"house sound" that is tailored in a certain way that doesn't always fit one's own preferences.

Llamatron is an effort to construct an ideal DAW, one that does support external plugins, MIDI
and WAV export, and so on, but is a largely self-contained production and live performance environment.

Llamatron is also completely open source and 100% free.

It aims to both be easier to use, and also extremely powerful, with no corners cut.

Llamatron is designed for emergent behavior -- different people will use llamatron
in very different ways, producing very different kinds of music.

## Composing at the Scale of a Song

A traditional DAW is good at finishing music: instruments, effects, automation, mixing.
Trying a structural idea there is costly: changing a song's key, swapping the
bass line under every section or reordering a riff means editing many clips
by hand.

llamatron composes at the scale of a whole song, precise enough to change one
note and broad enough to recast whole sections at once. Its notes aren't tied
to a clip: patterns are shared between clips, and clips can contain multiple
patterns in a sequence.  Patterns have directions, and clips can play their patterns
in different orders, including randomly.

Llamatron's save format is a YAML file, though it is not intended to be edited
by humans.  This does, however, make it fairly easy to store in git and see 
how it evolves over time.

llamatron can play a song or set in real time but also exports a song as a Live set or MIDI
files in seconds. 

## Shared Patterns

In many grid based DAWs, a clip owns its notes: a riff on three tracks is three copies, each
edited separately. In llamatron a pattern is written once and clips refer to
it by name, so a change to the pattern reaches every clip that references it. 

Should one want to edit the copies, hitting the "F" key on the object invokes the "Fracture" feature,
breaking the links, and allowing hand editing of unique versions.

## Degrees and Scales

Patterns in llamatron are stored in scale degrees, not as note names, allowing easy key/scale
re-assignment of an entire song or just specific scenes.

Chords are stored by their format, not their pitches as well, so chord changes come along for
the ride when changing keys or adjusting their base notes up or down.  Everything stays
musical and accurate.

Scales can be named and quickly reassigned, so a scale object can represent a particular part
of the song, as opposed to strictly being "C Major" and so on.  

Implementing a key change in llamatron is as simple as dragging a scale object to the 
the scenes that need to use it, and later, should we wish to make new choices, we can edit
the scale object to pick a new root or mode, and so on.

Drum patterns, naturally, are scale exempt, so we never have to be concerned about scale changes
moving our drum choices around.

## Synth and Effects

As mentioned elsewhere we have a growing curated but eclectic collection of instruments and effects based
on personal preferences, which continue to improve and evolve.

There's a particular focus on vintage monosynths, classic techno, and chiptune, but also there
will be a fair amount done around physical modelling, amplifiers, speakers, and so on.  A lot of 
attention is given to timbre and sonic character and many things do not make the cut.

The effects collections tend to be inspired by best-of-breed vintage gear and modern favorites, rather than
trying to model common DAW effects.

Part of the program is bringing forward a lot of great choices from years with the hobby and making
these sounds accessible, rather than drowing someone in seas of similar or mediocre presets.

## Generators

Llamatron contains an extensive set of what are effectively MIDI effects, they take incoming note
data and modify the patterns.

These include support for automatic voice leading, guitar strumming, phrasing (based on time signatures),
and volume adjustments that take into account other instruments.  All of these are optional features,
but extensively powerful.  Generally these are presented in ways that should make sense to musicians, for
instance timing and phrasing features apply to the patterns in the track, are often time-signature and
grouping aware (yay, math rock), and so on.

The arpeggiator in llamatron is quite powerful as well, supporting applying patterns of its own across
existing notes.

The "playing style" generator is heavily integrated with llamatron's built-in Guitar synth, actually
influencing how the strings are hit, not just providing MIDI data to influence an engine.  Because
llamatron is a complete integrated system, the synth can actually look ahead to upcoming MIDI notes,
further extending the potentials of synergistic leverage.

## Hardware Sequencer Influences

Generally everything in llamatron is presented as a hybrid between a piano roll and a step sequencer grid,
where various attributes can be edited below the piano roll.

Of all hardware sequencers, our absolute favorite is the Sequentix Cirklon, where we take
some ideas for pattern direction.  Rather than implementing accumulators though, we have "draws"
which work more like a deck of cards where we can control what is in the deck, and there are eight
such decks.

Note grabs, ratchets (awesome!), CC rows, and ties, work somewhat similar to the Cirklon.

A major difference of course is the arrange grid, which is much more DAW based, so llamatron is 
essentially a synthesis of many different worlds and approaches.  We do not offer accumulators or comparison 
mathematics, preferring a bit more intentional composition, though note probability is offered.

The arpeggiator is fairly influenced from the Elektron Monomachine, having any number of steps, and being able to offset
a note up or down -- but this time, in terms of scale degrees, so the music always sounds more or less "right".  Some
synthesizer voices also have their own high-speed arpeggiators in addition to this feature.

## Controlled Chance

It is not required to adopt randomness in your compositions, but llamatron has quite a lot of support for it.

llamatron offers probability per step, random and brownian play directions,
various modular-inspired modulators on built-in synth instruments, draws dealt in a random order, and so on.

## Live Play

All patterns can be edited in real time during live playback and all instrument synthesis parameters can be tweaked
live as well.

Pattern queuing is somewhat similar to Ableton, though there are differences in the ways that clips trigger various
clips that are designed to be somewhat easier to use.  

It is easier to loop many clips and as long as one clip
remains unlooped the default behavior will continue to trigger the next scene in a line without any need for manual
triggering or extra configuration.

Scenes automatically trigger the next-scene and there is no session view, only the grid. 

## Step Recording

MIDI keyboards are supproted for (non-real time) recording in multiple modes.

## Timing and Performance

Llamatron is built in Rust to achieve extremely tight audio and MIDI timing, and is especially good on OS X using
CoreMIDI.

## Interface

While somewhat originally inspired by ASCII trackers, llamatron has a full GUI interface that today has no resemblance.  

Everything can be manipulated by keyboard and mouse and is designed to encourage exploration and experimentation.

Drag and drop is fairly widely supported for a range of operations, such as applying patterns, scales, and grooves
from the sidebar.

(Llamatron's UI is built using Tauri, a Rust-based browser layer, using TypeScript and Preact).

## Other DAWs

Llamatron can export MIDI stems and a WAVs for working with other DAWs, as well as combined WAV files for upload to
sites like SoundCloud.

As mentioned elsewhere, the main interface can also be recorded for uploading to Youtube, including during live takes.

## Continual Development

Llamatron is always being developed, particularly in terms of UX features and synths and effects.  Many features
are still to come.

## Non-Goals

llamatron is not an audio editor and the synths and effects plugins are fairly curated. We are trying to achieve lots of 
sweet spots and favorite sounds with minimal chaff.

There are many audio plugins we love that are never going to be emulated well in llamatron. Llamatron will never contain a world-class
 sample-based platform (Kontakt, Orchestral Tools SINE, etc), but does play some basic samples through FluidSynth.  We do 
support VST3 instruments and effects. Keyswitch support was implemented in llamatron specifically to support some of these programs over external MIDI.

We're not going to try to build synths and effects for everything. We are still big fans of a lot of external software, things like Synapse's Dune 3, Spectrasonics' 
Omnisphere/Keyscape, and so on.  In effects worlds, these include collections like Softube and world class reverbs (Seventh Heaven, Cinematic Rooms, etc).  Many of
these tools have been used on major albums and films. Using your favorite tools in llamatron alongside built-in synths and effects is encouraged, and nothing impairs mixing.

Being evolved from pattern sequencers, trackers, and so on - Llamatron does not support aftertouch or MPE.

Llamatron's instruments and effects are unlikely to built for seperate VST3/AU use as plugins of their own due to the ways they occasionally integrate
with other parts of the program, particularly the guitar/bass synth.


