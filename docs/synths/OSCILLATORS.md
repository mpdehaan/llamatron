# Oscillators

The oscillators are where a synth's sound begins. They make the raw tone, a
buzzing saw, a hollow square, a plucked string or a spoken word, and
everything after them, the filter, the envelopes and the effects, can only
shape what they provide. The oscillators are therefore what makes one built-in
synth different from another, and each type has a page of its own, listed
under [Synthesizers](../SYNTHS.md#synths).

![The Oscillators tile of an instrument](../screenshots/instrument_oscillators.png)

The type can be changed on the Oscillators tile, which exchanges the
oscillators alone and keeps the filter, the envelopes and the effects as they
are. This is different from Type above the tiles, which loads a whole synth.

## Voice Settings

Whatever their type, the oscillators share a few settings that decide how many
notes can sound together and how one note moves to the next.

| Setting | What it does |
| --- | --- |
| Voices | How many notes sound at once, from 1 to 8. Synths that always play one note at a time, such as Asheville, Oh3, Drone and Growl, do not have it, nor do drums, Organ, Stringy and Guitar. |
| Glide | Slides between notes, and plays the pattern's glide steps. It shows only when the synth plays one note at a time. |
| Glide time | How long a slide takes |
| Glide shape | How the pitch moves. See below. |
| Filter, on the Filter tile | With more than one voice, "Per note" gives each note its own filter. "Shared" uses one filter, moved by the newest note. |

| Glide shape | How the pitch moves |
| --- | --- |
| fixed log | Quickly at first, then slowly |
| fixed linear | Evenly, in the Glide time |
| linear | Evenly, in the Glide time for each octave, so wide leaps take longer |

A synth with one voice plays legato as a monosynth does. When one note is
still held as the next begins, the pitch slides to the new note and the
envelopes do not start again, so the two notes sound like one bent phrase.
Notes that merely touch are played separately. In a pattern, the row Glide
([Timing](../PATTERNS.md#timing)) is what makes a note overlap the next one,
so that is where slides are written. A chord on a synth with one voice plays
only its lowest note.
