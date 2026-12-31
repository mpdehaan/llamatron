# MIDI Input

Everything in llamatron can be done from the computer's keys and the mouse,
but a MIDI keyboard makes two things much better. A track's
instrument can be played by hand, which is the natural way to judge a sound while shaping
it, and notes can be written into a pattern by playing them, one step at a
time, so that a melody or a chord progression goes in as fast as it is found
on the keys. Nothing is recorded in real time, so there is no need to play
well or in tempo. MIDI keyboards work on a Mac only.

## Setting Up

![The MIDI tab of the Global window](screenshots/global_midi.png)

1. Plug in the keyboard.
2. Press `Ctrl+F`, or click the gear in the top bar, to open the
   [Global window](MODEL.md#global-settings).
3. On the **MIDI** tab, set **Device** to the keyboard.
4. Play a few keys. While the Global window is open, the keys play a plain
   sound, as a check of the keyboard.
5. To write notes with the keys, set **Recording**. It is Off by default, and
   the keys then only play.

| Setting | What it does |
| --- | --- |
| Device | The MIDI input that the keyboard is on |
| Channel | The channel the keys are heard on. |
| Recording | How keys write into a pattern: Off, Step-Recording, Step recording (continuous) or Cursor. See [Step Recording](#step-recording). |
| Audition notes | Whether notes sound as they are written. |
| Chords enabled | Whether keys held together are written as a chord. See [Chords](#chords). |
| Audition velocity | How loud every key sounds, whatever it is struck at. `Bksp` clears it, and the keys then sound as loud as they are struck. |

These settings apply to every set and are saved at once, on this computer.

## Recording and Audition Buttons

Recording and Audition notes change often during writing, so both
are also buttons in the bar with the llama, on every page. Each click on
**Recording** changes to the next way of recording: `Rec: Off`, `Rec: Step`,
`Rec: Step+` or `Rec: Cursor`.

## Trying Instruments

On a track's page the keyboard plays that track's instrument and writes
nothing, so the sound can be played while its settings are changed. On Arrange it
plays the instrument of whichever track the cursor is on, which makes it easy
to try a line against the song while the song plays. It makes no difference
what the track's Engine is: a hardware synth or a plugin is played the same
way as a built-in sound.

On a drum track the octave of a key does not matter. On a drum voice any C
plays the drum at its own pitch and the other keys tune it, and on a kit the
twelve keys from C to B play the kit's first twelve drums.

## Step Recording

Step recording writes what is played into the pattern, a step at a time. On the
[piano roll](PATTERNS.md#piano-roll), each key that is played and let go
becomes a note on the step where the cursor is, as long as the pattern's Entry
size, and the setting Recording decides what the cursor does next. How hard
a key is struck is not written, so the velocities are still set by hand.

| Recording | What happens after a note is written |
| --- | --- |
| Off | Nothing is written. The keys still play. |
| Step-Recording | The cursor moves on past the note. |
| Step recording (continuous) | The same, and a note on the pattern's last step adds a step after it, so the pattern grows with the playing. |
| Cursor | The cursor stays where it is. |

With Step-Recording a whole line can be played in without touching the
computer, and with Cursor keys can be tried on one step until the note
is right.

Each key is written as a degree of the clip's scale, like every note of a
pattern, and a key outside the scale is written with a sharp or a flat. The
keys never write into a drum kit's pattern.

## Chords

With Chords enabled on, a chord is played in as on a piano. All
the keys that are down between the first one pressed and the last one let go
become one chord, so C, E and G held together write a C major triad, in the
inversion that was played. A group of keys that llamatron has no chord name for is
written as its lowest key alone. With Chords enabled off, only the first key
pressed is written, which is safer for melodies played quickly.

## Audition Notes

With Audition notes on, every note sounds as it is written or as its pitch changes
on the piano roll, whether with the MIDI keyboard, the mouse or the computer's
keys, so the writing is heard. Turn it off when the song is playing
and the extra notes are a distraction.
