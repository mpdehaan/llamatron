# Why llamatron

Llamatron is a music composition and performance environment, existing somewhere
between the world of DAWs, software sequencers, and classic tracker applications.  It is 
essentailly a synthesis (pun intended) of these various tools.

While no DAW is needed, entire songs can be composed in llamatron, and can then
be finished in a DAW where greater control over mixing and mastering automation
(and higher quality effects) may be desired.

For people without DAW software, there are numerous built-in synthesizers and effects,
there is no intended need for such extra software, and these will continue to grow
and improve.

Some aspects of llamatron were inspired from some favorite software tools - Live's
grid, the Sequentix Cirklon's pattern engine, and the Elektron Monomachine's arpeggiator.
All systems however, have been extended and made fairly unique, especially in the way
they interrelate with each other.  

If this sounds a bit hard to explain, looking through the docs at the various screenshots,
then trying the program out by opening some of the files in "examples/" should quickly
help a new user get started.  Core features can be learned quickly, allowing more room
for exploration over time.

Much of llamatron is designed for emergent behavior -- different people will use llamatron
in very different ways, producing very differnet kinds of music.

## Composing at the Scale of a Song

A tradional DAW is good at finishing music: instruments, effects, automation, mixing.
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

llamatron can plays a song or set in real time but also exports a song as a Live set or MIDI
files in seconds. 

## Shared Patterns

In Live, a clip owns its notes: a riff on three tracks is three copies, each
edited separately. In llamatron a pattern is written once and clips refer to
it by name, so a change to the pattern reaches every clip that refernces it. 

References can be broken into individual copies using a feature called "fracture".
 
## Degrees and Scales

Patterns in llamatron are stored in scale degrees, not as note names, allowing easy key/scale
re-assignment of an entire song or just specific scenes.

Chords are stored by their format, not their pitches as well, so chord changes come along for
the ride when changing keys or adjusting their base notes up or down.  Everything stays
musical and accurate.

Scales can be named and quickly reassigned, so a scale object can represent a particular part
of the song, as opposed to strictly being "C Major" and so on. 

Drum patterns, naturally, are scale exempt, so we never have to concerned about scale changes
moving our drum choices around.

## Generators

Llamatron contains an extensive set of what are effectively MIDI effects, they take incoming note
data and modify the patterns.

These include support for automatic voice leading, guitar strumming, phrasing (based on time signatures),
and volume adjustments that take into account other instruments.  All of these are optional features,
but extensively powerful.

The arpeggiator in llamatron is quite powerful and is a generator itself.  Generators can be easily
applied via tab interfaces in multiple parts of the "Arrange" view - per track, per clip, and so on.  It is
possible to also stack an infinite number of these generators in a chain, and share settings of these
generators between clips and tracks.  For instance, this could be used to easily have a guitar player
change his playing style (or a keyboard part their accompanyment style) in different sections of a song.

## Hardware Sequencer Influences

The pattern editor is a step grid: a row per property, a column
per step, in sections that open and close. Tab switches to a piano roll of the
same pattern.  

Of all hardware sequencers, our absolute favorite is the Sequentix Cirklon, where we take
some ideas for pattern direction.  Rather than implementing accumulators though, we have "draws"
which work more like a deck of cards where we can control what is in the deck, and there are eight
such decks.

Note grabs, ratchers, CC rows, and ties, work somewhat similar to the Cirklon as well.

A major difference of course is the arrange grid, which is much more DAW based, so llamatron is 
essentially a synthesis of two different worlds of looking at music theory production -- three, if we count
the upgraded scale awareness.

The arpeggiator is fairly influenced from the Elektron Monomachine, having any number of steps, and being able to offset
a note up or down -- but this time, in terms of scale degrees, so the music always sounds more or less "right".  Some
synthesizer voices also have their own high-speed arpeggiators in addition to this feature.

## Controlled Chance

It is not required to adopt randomness in your compositions, but llamatron has quite a lot of support for it.

llamatron offers probability per step, random and brownian play directions,
randomized arpeggiator orders, "drift" features that can alter velocity, CCs, and base pitch slowly across a song, 
various modulators on instruments, draws dealt in a random order, and lists of generators that stack these on a clip.

## Live Play

All patterns can be edited in real time during live playback and all instrument synthesis parameters can be tweaked
live as well.

Pattern queing is somewhat similar to Ableton, though there are differences in the ways that clips trigger various
clips that are designed to be somewhat easier to use.  It is easier to loop many clips and as long as one clip
remains unlooped the default behavior will continue to trigger the next scene in a line without any need for manual
triggering or extra configuration.

## Timing and Performance

Llamatron is built in Rust to achieve extremely tight audio and MIDI timing, and is especially good on OS X using
CoreMIDI.

## Interface

While somewhat originally inspired by ASCII trackers, llamatron has a full GUI interface.  Everything can be manipulated
by keyboard and mouse and is designed to encourage exploration and experimentation.

Drag and drop is fairly widely supported for a range of operations, such as applying patterns, scales, and grooves
from an omni-present sidebar.

Llamatron's UI is built using Tauri, a Rust-based browser layer, using TypeScript and Preact.

## Other DAWs

Llamatron can export WAV stems and MIDI for integration (and finishing tracks) in all DAWs, but only offers a native
export format for Ableton Live.

## Song Wizard

Llamatron contains an emerging "song wizard" that creates tunes with some user choices in various genres.  They are not
created by AI cloud software or trained models, but the program itself - though they almost always need human editing to
sound "good" and are basically starting points.  You can always of course start a song for scratch, but this can be a
fun way to try something out, to explore some of the built-in synths by changing the chosen sounds, and to learn a bit
about some of the features of the program.

## Continual Development

Llamatron is always being developed, particularly in terms of UX features and synths and effects.  Many features
are still to come.

## Non-Goals

llamatron is not an audio editor and the synths and effects plugins are fairly curated, trying to achieve lots of 
sweet spots and favorite sounds with minimal chaff.

There are many audio production plugins we love that are never going to be emulated well in llamatron, nor is it likely
to ever contain a sample-based platform (Kontakt, Orchestral Tools SINE, etc). Keyswitch support was implemented in llamatron
specifically to support some of these programs over external MIDI.

Some of our favorite commerical products would be ideally triggered via external MIDI -- things like Synapse's Dune 3, Spectrasonic's 
Omnisphere/Keyscape, and so on.  Some of the very best mixing software (Softube) or effects (Seventh Heaven, Cinematic Rooms) would still
need to be applied in a DAW. 

There's an amazing world out there of plugins (and hardware) to explore.

Being evolved from pattern sequencers, trackers, and so on - Llamatron does not support aftertouch or MPE.

Llamatron *MAY* become a VST/Au/Component host in the future, though this is not an immediate priority.



