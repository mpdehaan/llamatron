# MIDI Input

A MIDI keyboard plugged into the computer serves two purposes. In the pattern
editor its keys write notes step by step, which is quicker than typing each
note's degree and octave. On a track's pages its keys play the track's
instrument, so that a sound can be tried out from the keys while its settings
change. A built-in instrument's synced LFOs and echoes follow the song's tempo:
the tempo it plays at while it plays, else the tempo the song is set to.
MIDI keyboards work on a Mac only.

## Setting Up

![The MIDI tab of the Global window](screenshots/global_midi.png)

1. Plug in the keyboard.
2. Press `Ctrl+F`, or click the gear beside the set's file name at the top, to
   open the [Global window](MODEL.md#global-settings).
3. On the **MIDI** tab, set **Device** to the keyboard. The picker lists the
   computer's MIDI inputs as it opens.
4. Play a few keys. While the Global window is open the keys play a piano
   through FluidSynth where it is installed, else the built-in synth's Basic
   sound, so the keyboard can be checked before going on. Nothing is written.
5. Set **Recording** to the way keys write into a pattern. Recording is Off by
   default, so the keys only play.

| Setting | What it does |
| --- | --- |
| Device | The MIDI input the keyboard plays through. A saved input the computer does not have now reads `(not connected)`. |
| Channel | The channel the keys are heard on. By default it is `Any`. |
| Recording | How keys write into a pattern: Off, Step-Recording, Step recording (continuous) or Cursor. See [Step Recording](#step-recording). |
| Audition notes | Whether notes sound as they are written. On by default. See [Audition Notes](#audition-notes). |
| Chords enabled | Whether keys held together are written as a chord. Off by default. See [Chords](#chords). |
| Audition velocity | How loud every key sounds, whatever it is struck at. 100 by default. `Bksp` clears it to `(keyboard)`, and the keys then sound as loud as they are struck. A key's velocity is never written. |

These settings apply to every set and are saved at once in
`~/.llamatron/settings.yml`, never in a set's file.

## Marks in the Pattern Editor

Two marks stand at the upper right of the pattern editor. The MIDI port mark
shows Recording as `OFF`, `STEP`, `STEP+` or `CURSOR`, dim while it is off. A
click on it steps Recording to its next way, after Cursor back to Off. The
headphones show Audition notes, slashed while it is off. A click on them
turns it on or off. A kit pattern shows neither mark, and the keys write
nothing into it.

## Step Recording

In the pattern editor, a key writes a note where the cursor stands once every
key is let go. In the Grid it writes the step's Degree, `#/b` and Octave. On
the [piano roll](PATTERNS.md#piano-roll) it writes a note of the Entry size.
On a drum voice pattern it writes the step's Note in the set's Drum octave,
whatever octave the key is in, so that any C writes the C the drum plays as
C1 ([Octave Numbering](MODEL.md#octave-numbering)). Each entry is one
undo step. How hard a key is struck is not written.

On the piano roll, a key whose row is off screen scrolls the rows until it is on
screen, whatever Recording is.

| Recording | What happens after an entry |
| --- | --- |
| Off | Nothing is written. The keys still play. |
| Step-Recording | The cursor moves on, one step in the Grid and past the note on the piano roll. |
| Step recording (continuous) | As Step-Recording, but an entry on the pattern's last step adds a step after it and moves onto it, so the pattern grows as it is played. On the piano roll, a note running past the end adds the steps it needs. At 4,096 steps the pattern grows no more. |
| Cursor | The cursor stays where it is. |

A key is written in the scale of the clip the pattern editor was opened from.
Opened from the sidebar, the editor uses the scale of the first clip playing
the pattern in Arrange's order, else the song's scale, else C major. A key
outside the scale is written with a sharp or a flat.

## Chords

With Chords enabled on, every key pressed from the first until all are let
go is one chord, so C, then E, then G held together write a C major triad.
The chord is written as the step's Degree, Chord and Inversion. A chord the
Chord row cannot name is written as its lowest key, and a message over the page
says `chord not recognized`. With Chords enabled off, only the first key pressed
is written. Every key held still sounds.

## Audition Notes

With Audition notes on, every key held sounds on the track's instrument from
press to release, whatever Recording is, at Audition velocity. A
note written or changed in pitch by a click, by typing, by `[` and `]`, by
`Space` or the period's sharp or flat on the piano roll, or by a chord chosen
in the Chord dialog also sounds once. A note dragged up or down on the piano
roll sounds at each new pitch it reaches, and a note dragged sideways stays
silent. With Audition notes off, the pattern editor writes notes silently.

## Trying Instruments

On a track's page, a clip's page and an instrument page, the keys always play
that track's instrument, every key held sounding as long as it is held, at
Audition velocity, and write nothing. They play it too on a page of its own
opened from one of these to edit a setting, such as the steps of SID's
Arpeggio or an arpeggiator's Offsets. These pages show no marks. On Arrange the keys
play the instrument of the track whose header or clip the cursor is on, in
the same way. The keys play the track's own instrument, whatever its Engine,
a plugin included, while the song is stopped and while it plays; a key on a
muted track makes no sound, and neither does a key on a track that is silent
because another track is soloed. Stop ends the song's notes and leaves a key that is
down sounding until it is let go. A change to the instrument's sound made while
a key is held reaches that key at once, without pressing it again. On Speech, each key
[says the words](synths/oscillators/SPEECH.md#words-from-a-midi-keyboard) of
the instrument's preview words.

On a drum track, the octave a key is in makes no difference, so the drums
sound right whatever octave the keyboard plays in. The notes here are named
with middle C as C3 ([Octave Numbering](MODEL.md#octave-numbering)). On a drum
voice track, a key plays the drum in the set's Drum octave, so that any C plays
the drum as C1 (MIDI note 36) does. On a MechaDrum kit, the keys play the kit's
voices in the order the kit lists them. Any C plays the first voice, the kick, any C#
the second, and so on up to B, the twelfth. On a kit of more than twelve
voices, the keys from C2 up play the voices past the twelfth, C2 the
thirteenth, C#2 the fourteenth, and so on. Every other track plays each key's
own note.
